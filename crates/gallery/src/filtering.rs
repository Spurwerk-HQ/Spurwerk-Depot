// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Checks the complete set of routes and the resulting localised vehicle selections.

use crate::catalogue::Language;
use crate::page::Page;
use crate::view;

fn html(name: &str) -> String {
    let page = Page::named(name).expect("known sample");
    view::render(page)
        .unwrap()
        .replace(['\u{2068}', '\u{2069}'], "")
}

#[test]
fn the_filter_only_shows_fitted_drives_in_each_language() {
    for language in Language::ALL {
        let tag = language.tag();
        let all = html(&format!("{tag}.html"));
        let filtered = html(&format!("{tag}-fitted.html"));
        let (plural, singular) = match language {
            Language::English => ("2 locomotives", "1 locomotive"),
            Language::German => ("2 Lokomotiven", "1 Lokomotive"),
        };
        assert!(all.contains(plural));
        assert!(all.contains(&format!(r#"method="get" action="{tag}-fitted.html""#)));
        assert!(all.contains("H0-002"));
        assert!(filtered.contains(singular));
        assert!(filtered.contains("H0-001"));
        assert!(!filtered.contains("H0-002"));
        assert!(filtered.contains(&format!(r#"method="get" action="{tag}.html""#)));
        for choice in Language::ALL {
            let route = format!(r#"href="{}-fitted.html""#, choice.tag());
            assert!(filtered.contains(&route));
        }
    }
}

#[test]
fn selecting_the_second_vehicle_preserves_the_article_default() {
    for language in Language::ALL {
        let tag = language.tag();
        let selected = html(&format!("{tag}-002.html"));
        let initial = html(&format!("{tag}.html"));
        let (label, inherited) = match language {
            Language::English => ("Measured on this locomotive", "Article default"),
            Language::German => ("An dieser Lok gemessen", "Artikelwert"),
        };
        assert!(selected.contains(label));
        assert!(selected.contains("212 mm"));
        assert!(initial.contains(inherited));
        assert!(initial.contains("208 mm"));
        assert!(!initial.contains("212 mm"));
        for page in [selected, initial] {
            assert!(page.contains("200 mm"));
            assert!(page.contains("36 mm"));
            assert_eq!(page.matches(r#"aria-current="true""#).count(), 1);
            assert!(!page.contains("<script"));
        }
    }
}

#[test]
fn request_names_are_an_exact_closed_set() {
    for page in Page::all() {
        assert_eq!(Page::named(&page.name()), Some(page));
    }
    assert_eq!(Page::all().count(), 16);
    for other in [
        "../en-GB.html",
        "de-DE.html?",
        "en-GB.html#id",
        "en-GB-003.html",
        "en-GB-move-result.html",
        "de-DE-move-layout.html?confirm",
        "",
    ] {
        assert_eq!(Page::named(other), None);
    }
}
