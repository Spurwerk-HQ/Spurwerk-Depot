// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! INV-07 comparison and confirmation in the script-free gallery.

use std::collections::BTreeSet;

use crate::catalogue::Language;
use crate::duplicate_page::{AdoptedField, Choices, DuplicatePage, Side};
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
fn only_adopted_fields_offer_a_blocked_reversal_example() {
    for name in Side::ALL {
        for number in Side::ALL {
            for language in Language::ALL {
                let result = page(language, DuplicatePage::Joined(Choices { name, number }));
                for (field, decision) in [("name", name), ("number", number)] {
                    let file = format!("{}-duplicates-blocked-{field}.html", language.tag());
                    assert_eq!(
                        result.contains(&format!("href=\"{file}#result\"")),
                        decision == Side::Source
                    );
                }
            }
        }
    }
}

#[test]
fn later_edits_block_reversal_even_if_the_target_value_matches_again() {
    for (field, original, changed) in [
        ("name", "Rungenwagen H0", "Rungenwagen H0 kurz"),
        ("number", "000-73", "000-74"),
    ] {
        for language in Language::ALL {
            let file = format!("{}-duplicates-blocked-{field}.html", language.tag());
            let state = DuplicatePage::all()
                .find(|state| state.file(language) == file)
                .expect("blocked reversal page");
            let html = page(language, state);
            let (_, articles) = html.split_once("A-017").expect("source");
            let (source, target) = articles.split_once("A-024").expect("destination");
            for (record, before, now, first, last) in [
                (source, original, changed, 1, 2),
                (target, original, original, 2, 4),
            ] {
                let values = record
                    .split("<dd>")
                    .skip(1)
                    .map(|part| part.split_once("</dd>").expect("value").0)
                    .collect::<Vec<_>>();
                assert_eq!(values, [before, now]);
                let plain = record.replace(['\u{2068}', '\u{2069}'], "");
                let (_, after_first) = plain
                    .split_once(&format!("Revision {first}</dt><dd>{before}</dd>"))
                    .expect("revision and value at confirmation");
                assert!(after_first.contains(&format!("Revision {last}</dt><dd>{now}</dd>")));
            }
            assert!(!html.contains("<form"));
            let (_, main) = html.split_once(r#"id="result""#).expect("result");
            assert_eq!(main.matches("<a ").count(), 1);
            assert!(main.contains(&format!(
                "href=\"{}#result\"",
                DuplicatePage::START.file(language)
            )));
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
        Language::ALL.len() * (comparisons + 2 * complete + AdoptedField::ALL.len())
    );
}
