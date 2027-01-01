// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Checks navigation and accessible references in the generated gallery fixtures.

use std::collections::{BTreeMap, BTreeSet};

use crate::catalogue::Language;
use crate::page::Page;
use crate::view;

fn attributes<'a>(html: &'a str, prefix: &'static str) -> impl Iterator<Item = &'a str> {
    html.split(prefix).skip(1).map(|rest| {
        rest.split_once('"')
            .expect("the renderer closes each quoted attribute")
            .0
    })
}

#[test]
fn the_first_link_bypasses_the_banner_in_each_language() {
    for page in Page::all() {
        let html = view::render(page).expect("render gallery page");
        let text = if page.name().starts_with("de-DE") {
            "Zum Inhalt"
        } else {
            "Skip to content"
        };
        let (header, _) = html.split_once("<header").expect("page banner");
        assert!(header.contains(r#"dir="ltr""#));
        assert!(header.contains(&format!(r##"href="#content">{text}</a>"##)));
        let (_, body) = header.split_once("</head>").expect("page body");
        assert_eq!(attributes(body, r#" href=""#).next(), Some("#content"));
        assert!(html.contains(r#"<main id="content" tabindex="-1">"#));
    }
}

#[test]
fn placement_regions_keep_their_visible_labels() {
    for page in Page::all() {
        let label = match page {
            Page::Locate(_) => "box-label",
            Page::Placement { .. } => "check",
            Page::Placed(_) => "placed",
            Page::Results { .. }
            | Page::Vehicle { .. }
            | Page::Wagon(_)
            | Page::Movement { .. } => {
                continue;
            }
        };
        let html = view::render(page).expect("render placement page");
        assert_named_region(&html, label);
    }
}

fn assert_named_region(html: &str, label: &str) {
    let name = format!(r#"role="region" aria-labelledby="{label}""#);
    assert_eq!(html.matches(&name).count(), 1, "expected region {label}");
    assert_eq!(
        attributes(html, r#" id=""#)
            .filter(|id| *id == label)
            .count(),
        1
    );
}

#[test]
fn standalone_forms_keep_their_field_labels_as_region_names() {
    for language in Language::ALL {
        let lookup = crate::boxes::render(language, None).expect("render box lookup");
        let length = crate::length_form::render(language, None).expect("render length entry");
        assert_named_region(&lookup, "box-label");
        assert_named_region(&length, "length-label");
    }
}

#[test]
fn labels_and_descriptions_resolve_once_on_the_same_page() {
    for page in Page::all() {
        let html = view::render(page).expect("render gallery page");
        check_ids(&html, &page.name());
    }
}

fn check_ids(html: &str, page: &str) {
    let mut ids = BTreeSet::new();
    for id in attributes(html, r#" id=""#) {
        assert!(
            !id.is_empty() && ids.insert(id),
            "invalid id {id:?} on {page:?}"
        );
    }
    for attribute in [
        r#" for=""#,
        r#" aria-labelledby=""#,
        r#" aria-describedby=""#,
    ] {
        for value in attributes(html, attribute) {
            assert!(!value.trim().is_empty(), "empty {attribute} on {page:?}");
            for id in value.split_ascii_whitespace() {
                assert!(ids.contains(id), "missing {id} for {attribute} on {page:?}");
            }
        }
    }
}

#[test]
fn each_index_reaches_its_whole_language_without_switching() {
    let pages: BTreeMap<_, _> = Page::all()
        .map(|page| {
            (
                page.name(),
                view::render(page).expect("render gallery page"),
            )
        })
        .collect();
    check_navigation(&pages, "");
}

#[test]
fn track_indexes_reach_every_transfer_and_resolve_all_labels() {
    let mut pages = BTreeMap::new();
    for state in crate::track_page::TrackPage::all() {
        for language in Language::ALL {
            let name = state.name(language);
            let html = crate::track_view::render(language, state).expect("render track page");
            check_ids(&html, &name);
            assert!(pages.insert(name, html).is_none());
        }
    }
    assert_eq!(pages.len(), 86);
    check_navigation(&pages, "-tracks");
}

fn check_navigation(pages: &BTreeMap<String, String>, suffix: &str) {
    for language in Language::ALL {
        let tag = language.tag();
        let index = format!("{tag}{suffix}.html");
        let mut pending = vec![index.as_str()];
        let mut visited = BTreeSet::new();
        while let Some(name) = pending.pop() {
            if !visited.insert(name) {
                continue;
            }
            let (_, body) = pages[name].split_once("</head>").expect("gallery body");
            let links = attributes(body, r#" href=""#);
            for url in links.chain(attributes(body, r#" action=""#)) {
                let mut parts = url.splitn(2, '#');
                let target = match parts.next().expect("destination path") {
                    "" => name,
                    path => path,
                };
                let Some(destination) = pages.get(target) else {
                    panic!("unknown destination {url} on {name}");
                };
                if let Some(id) = parts.next() {
                    assert!(
                        attributes(destination, r#" id=""#).any(|value| value == id),
                        "missing destination {url} from {name}"
                    );
                }
                if target.starts_with(tag) {
                    pending.push(target);
                }
            }
        }
        for name in pages.keys().filter(|name| name.starts_with(tag)) {
            assert!(
                visited.contains(name.as_str()),
                "{name} unreachable from {index}"
            );
        }
    }
}
