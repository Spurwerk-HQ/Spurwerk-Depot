// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Script-free placement decisions for the synthetic wagon.

use crate::catalogue::Language;
use crate::page::Page;
use crate::view;

fn main(language: Language, suffix: &str) -> String {
    let name = format!("{}-{suffix}.html", language.tag());
    let html = view::render(Page::named(&name).expect("known route")).unwrap();
    assert!(!html.contains("<script"));
    let (_, body) = html.split_once("<main>").unwrap();
    body.replace(['\u{2068}', '\u{2069}'], "")
}

#[test]
fn the_wagon_links_to_the_trial_and_only_a_short_position_requires_an_override() {
    for language in Language::ALL {
        let tag = language.tag();
        let wagon = main(language, "wagon");
        assert!(wagon.contains(&format!(r#"id="place" href="{tag}-place.html#check""#)));
        for suffix in ["place", "place-short", "place-unknown", "place-occupied"] {
            let page = main(language, suffix);
            for item in ["H0-003", "H0-017", "04", "124 mm"] {
                assert!(page.contains(item));
            }
            assert!(page.contains(&format!(r#"href="{tag}-wagon.html#place""#)));
            for field in page.split("<input").skip(1) {
                let (attributes, _) = field.split_once('>').unwrap();
                assert!(!attributes.contains(" checked"));
            }
            assert!(!page.contains("-move.html"));
            assert_eq!(
                page.contains(r#"type="checkbox" required"#),
                suffix == "place-short"
            );
            let action = format!(r#"action="{tag}-placed.html#placed""#);
            assert_eq!(page.contains(&action), suffix != "place-occupied");
            if suffix == "place-occupied" {
                assert!(!page.contains("<form"));
            }
            if suffix == "place-short" {
                assert!(page.contains("120 mm"));
            }
            if suffix == "place-unknown" {
                assert!(page.contains(match language {
                    Language::English => "Unknown",
                    Language::German => "Unbekannt",
                }));
                assert!(!page.contains("0 mm"));
            }
        }
    }
}

#[test]
fn recorded_location_links_to_undo_and_a_separate_conflict() {
    for language in Language::ALL {
        let tag = language.tag();
        let page = main(language, "placed");
        for item in ["H0-003", "H0-017", "04", r#"id="placed" tabindex="-1""#] {
            assert!(page.contains(item));
        }
        assert!(page.contains(&format!(r#"href="{tag}-wagon.html#place""#)));
        assert!(page.contains(&format!(r#"href="{tag}-move.html#comparison""#)));
        assert!(!page.contains("-result.html"));
    }
}
