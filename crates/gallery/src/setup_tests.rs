// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! First local administrator and separate inventory choice.

use crate::catalogue::{Catalogue, Language, Message};
use crate::setup::{self, Step};

#[test]
fn confirmation_precedes_the_private_inventory_choice() {
    for language in Language::ALL {
        let start = setup::render(language, Step::Proof).unwrap();
        let review = setup::render(language, Step::Review).unwrap();
        assert!(start.contains(&Step::Review.file(language)));
        assert!(!start.contains(&Step::Inventory.file(language)));
        assert!(review.contains("Demo 01"));
        assert!(review.contains(&format!(
            "action=\"{}#result\"",
            Step::Inventory.file(language)
        )));
        for result in [Step::AdminOnly, Step::Private] {
            assert!(!review.contains(&result.file(language)));
        }
    }
}

#[test]
fn skipping_preserves_only_the_administrator_role() {
    for language in Language::ALL {
        let catalogue = Catalogue::load(language).unwrap();
        let choice = setup::render(language, Step::Inventory).unwrap();
        let skip = catalogue.text(Message::SETUP_SKIP).unwrap();
        let create = catalogue.text(Message::SETUP_CREATE).unwrap();
        let server = Step::AdminOnly.file(language);
        let private = Step::Private.file(language);
        assert!(choice.contains(&format!(r#"<a href="{server}#result">{skip}</a>"#)));
        assert!(choice.contains(&format!(r#"action="{private}#result""#)));
        assert!(choice.contains(&format!(">{create}</button>")));
        let skipped = setup::render(language, Step::AdminOnly).unwrap();
        let created = setup::render(language, Step::Private).unwrap();
        let server_only = catalogue.text(Message::SETUP_SERVER).unwrap();
        let ownership = catalogue.text(Message::SETUP_PRIVATE).unwrap();
        assert!(skipped.contains(&server_only) && !skipped.contains(&ownership));
        assert!(created.contains(&ownership) && !created.contains(&server_only));
    }
}

#[test]
fn every_step_is_local_and_preserved_across_languages() {
    for language in Language::ALL {
        for step in Step::ALL {
            let html = setup::render(language, step).unwrap();
            assert_eq!(html.matches("<h1 ").count(), 1);
            assert!(html.contains(r#"<h1 id="result" tabindex="-1">"#));
            for locale in Language::ALL {
                let tag = locale.tag();
                let file = step.file(locale);
                assert!(html.contains(&format!("hreflang=\"{tag}\" href=\"{file}\"")));
            }
            let (_, main) = html.split_once("<main ").unwrap();
            assert!(main.contains(r#"<nav aria-labelledby="setup-heading">"#));
            let (summary, actions) = main.split_once("<nav ").unwrap();
            assert!(!summary.contains("<button"));
            assert!(actions.contains("#result\""));
            for forbidden in ["<input", "<script", "://", "method=\"post\"", "?"] {
                assert!(!main.contains(forbidden));
            }
        }
    }
}

#[test]
fn expired_or_cancelled_exercises_only_offer_a_restart() {
    for language in Language::ALL {
        for step in [Step::Proof, Step::Review] {
            let html = setup::render(language, step).unwrap();
            for stop in [Step::Cancelled, Step::Expired] {
                assert!(html.contains(&stop.file(language)));
                let result = setup::render(language, stop).unwrap();
                let (_, main) = result.split_once("<main ").unwrap();
                assert!(main.contains(&Step::Proof.file(language)));
                assert_eq!(main.matches("href=").count(), 1);
                assert!(!main.contains("<form"));
            }
        }
    }
}
