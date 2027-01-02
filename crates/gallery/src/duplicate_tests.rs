// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! INV-07 comparison and confirmation in the script-free gallery.

use std::collections::BTreeSet;

use crate::catalogue::Language;
use crate::duplicate_page::{Choices, DuplicatePage, Side};
use crate::duplicate_view;

fn page(language: Language, state: DuplicatePage) -> String {
    duplicate_view::render(language, state).expect("duplicate gallery page")
}

#[test]
fn matching_numbers_do_not_choose_a_name_or_confirm_a_merge() {
    let german = Language::German;
    let initial = page(german, DuplicatePage::START);
    assert!(initial.contains("Zielartikel"));
    assert!(initial.contains("A-024"));
    assert!(initial.contains("A-017"));
    assert_eq!(initial.matches("00120340").count(), 1);
    assert!(initial.contains("000-73"));
    assert!(!initial.contains("aria-current=\"true\""));
    assert!(!initial.contains("<form"));
    assert!(!initial.contains("Vorschau öffnen"));
    for partial in [
        DuplicatePage::Compare(Some(Side::Source), None),
        DuplicatePage::Compare(None, Some(Side::Target)),
    ] {
        let html = page(german, partial);
        assert_eq!(html.matches("aria-current=\"true\"").count(), 1);
        assert!(!html.contains("Vorschau öffnen"));
        assert!(!html.contains("<form"));
    }
}

#[test]
fn either_decision_can_come_first_without_losing_the_other() {
    for language in Language::ALL {
        let first = page(language, DuplicatePage::START);
        for name in Side::ALL {
            for number in Side::ALL {
                let ready = DuplicatePage::Compare(Some(name), Some(number)).file(language);
                for (partial, field, other) in [
                    (
                        DuplicatePage::Compare(Some(name), None),
                        "designation",
                        "number",
                    ),
                    (
                        DuplicatePage::Compare(None, Some(number)),
                        "number",
                        "designation",
                    ),
                ] {
                    let file = partial.file(language);
                    assert!(first.contains(&format!("href=\"{file}#{field}\"")));
                    assert!(page(language, partial).contains(&format!("href=\"{ready}#{other}\"")));
                }
            }
        }
    }
}

#[test]
fn confirmation_follows_the_preview_and_preserves_every_choice() {
    for name in Side::ALL {
        for number in Side::ALL {
            let choices = Choices { name, number };
            let ready = DuplicatePage::Compare(Some(name), Some(number));
            let preview = DuplicatePage::Preview(choices);
            let result = DuplicatePage::Joined(choices);
            for language in Language::ALL {
                let compare = page(language, ready);
                assert!(compare.contains(&format!("href=\"{}#result\"", preview.file(language))));
                assert!(!compare.contains("<form"));
                let review = page(language, preview);
                let (_, control) = review.split_once("<button").expect("confirmation control");
                let (button, _) = control.split_once("</button>").expect("button label");
                assert!(button.contains("A-017") && button.contains("A-024"));
                assert!(review.contains(r#"aria-labelledby="merge-action""#));
                assert!(review.contains(&format!("href=\"{}#result\"", ready.file(language))));
                assert!(review.contains(&format!("action=\"{}#result\"", result.file(language))));
                assert!(review.contains(&format!(
                    "href=\"{}#result\"",
                    DuplicatePage::START.file(language)
                )));
                let joined = page(language, result);
                assert!(!joined.contains("<form"));
                for html in [review, joined] {
                    assert!(html.contains(&format!("<dd>{}</dd>", name.designation())));
                    assert_eq!(html.contains("<dd>000-73</dd>"), number == Side::Source);
                    assert!(html.contains("A-024"));
                }
            }
        }
    }
}

#[test]
fn local_navigation_covers_every_page_with_both_languages() {
    let mut files = BTreeSet::new();
    for state in DuplicatePage::all() {
        for language in Language::ALL {
            assert!(files.insert(state.file(language)));
            let html = page(language, state);
            assert!(!html.contains("<script"));
            assert!(!html.contains("https:"));
            for choice in Language::ALL {
                assert!(html.contains(&format!("href=\"{}\"", state.file(choice))));
            }
        }
    }
    let comparisons = (Side::ALL.len() + 1).pow(2);
    let complete = Side::ALL.len().pow(2);
    assert_eq!(
        files.len(),
        Language::ALL.len() * (comparisons + 2 * complete)
    );
}
