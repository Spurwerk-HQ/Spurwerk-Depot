// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Navigation and state of the bilingual wagon example.

use crate::catalogue::Language;
use crate::page::Page;
use crate::view;

fn html(language: Language, suffix: &str) -> String {
    let name = format!("{}-move{suffix}.html", language.tag());
    let route = Page::named(&name).expect("known movement page");
    let page = view::render(route).expect("complete movement catalogue");
    assert!(page.contains(&format!(
        "<html lang=\"{}\" dir=\"ltr\" \
         data-flieder-forced-colors=\"system-screen\" \
         data-flieder-page=\"a4\">",
        language.tag()
    )));
    assert!(page.contains("H0-003"));
    let example = match language {
        Language::English => "Offline simulation",
        Language::German => "Offline-Simulation",
    };
    assert!(page.contains(example));
    for locale in Language::ALL {
        let href = format!(r#"href="{}-move{suffix}.html""#, locale.tag());
        assert!(page.contains(&href), "missing {href} on {name}");
    }
    for forbidden in ["<script", "://", "autofocus", " selected"] {
        assert!(!page.contains(forbidden), "{forbidden} in {name}");
    }
    let (_, movement) = page.split_once("<main ").unwrap();
    for forbidden in ["<input", " checked"] {
        assert!(!movement.contains(forbidden), "{forbidden} in {name}");
    }
    page
}

fn assert_comparison(language: Language, page: &str) {
    let values = match language {
        Language::English => [
            "Last saved",
            "H0-017",
            "Your pending edit",
            "H0 layout",
            "Current in Depot",
            "Workshop",
        ],
        Language::German => [
            "Zuletzt gespeichert",
            "H0-017",
            "Deine ausstehende Änderung",
            "H0-Anlage",
            "Aktuell in Depot",
            "Werkstatt",
        ],
    };
    assert!(page.contains(r#"id="comparison" tabindex="-1""#));
    let (_, rest) = page.split_once(r#"<dl class="comparison">"#).unwrap();
    let (mut comparison, _) = rest.split_once("</dl>").unwrap();
    assert_eq!(comparison.matches("<dt>").count(), 3);
    assert_eq!(comparison.matches("<dd>").count(), 3);
    for value in values {
        comparison = comparison.split_once(value).expect("label then location").1;
    }
}

#[test]
fn pending_offers_two_equal_reviews_without_submitting_or_preselecting() {
    for language in Language::ALL {
        let page = html(language, "");
        assert_comparison(language, &page);
        let tag = language.tag();
        let (_, main) = page.split_once("<main ").unwrap();
        assert_eq!(main.matches("<a ").count(), 2);
        for choice in ["layout", "workshop"] {
            let link = format!(r#"id="{choice}" href="{tag}-move-{choice}.html#review""#);
            assert!(main.contains(&link), "{link}");
        }
        for absent in [
            "<form",
            "<button",
            "aria-current",
            "aria-pressed",
            "-result.html",
        ] {
            assert!(!main.contains(absent), "{absent}");
        }
    }
}

#[test]
fn review_keeps_both_values_and_offers_cancellation_before_confirmation() {
    for language in Language::ALL {
        let tag = language.tag();
        for choice in ["layout", "workshop"] {
            let review = html(language, &format!("-{choice}"));
            assert_comparison(language, &review);
            let (_, panel) = review.split_once(r#"id="review" tabindex="-1""#).unwrap();
            let action = format!(r#"method="get" action="{tag}-move-{choice}-result.html#result""#);
            assert!(panel.contains(&action));
            let cancel = format!(r#"href="{tag}-move.html#{choice}""#);
            let (_, after_cancel) = panel.split_once(&cancel).expect("return to opener");
            assert!(after_cancel.contains(r#"<button type="submit""#));
            assert_eq!(review.matches("<button").count(), 1);
        }
    }
}

#[test]
fn the_simulated_outcome_matches_the_choice_and_links_back_to_the_pending_example() {
    for language in Language::ALL {
        let tag = language.tag();
        let outcomes = match language {
            Language::English => [("layout", "H0 layout"), ("workshop", "Workshop")],
            Language::German => [("layout", "H0-Anlage"), ("workshop", "Werkstatt")],
        };
        for (choice, location) in outcomes {
            let result = html(language, &format!("-{choice}-result"));
            let (_, feedback) = result.split_once(r#"id="result" tabindex="-1""#).unwrap();
            assert!(feedback.contains(r#"role="status""#));
            assert!(feedback.contains(&format!("<strong>{location}</strong>")));
            assert!(feedback.contains(&format!(r#"href="{tag}-move.html#comparison""#)));
            assert!(!result.contains("<form"));
            assert!(!result.contains("<button"));
        }
    }
}
