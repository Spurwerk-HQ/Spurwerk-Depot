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
fn labels_and_descriptions_resolve_once_on_the_same_page() {
    for page in Page::all() {
        let html = view::render(page).expect("render gallery page");
        let mut ids = BTreeSet::new();
        for id in attributes(&html, r#" id=""#) {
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
            for value in attributes(&html, attribute) {
                assert!(!value.trim().is_empty(), "empty {attribute} on {page:?}");
                for id in value.split_ascii_whitespace() {
                    assert!(ids.contains(id), "missing {id} for {attribute} on {page:?}");
                }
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
    for language in Language::ALL {
        let tag = language.tag();
        let index = format!("{tag}.html");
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
                let target = parts.next().expect("destination path");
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
