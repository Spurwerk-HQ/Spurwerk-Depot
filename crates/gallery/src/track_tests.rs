// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T02 and T12 for the offline track distribution.

use crate::catalogue::Language;
use crate::track_page::{Direction, TrackPage};
use crate::track_view;

fn page(language: Language, state: TrackPage) -> String {
    track_view::render(language, state)
        .expect("track gallery page")
        .replace(['\u{2068}', '\u{2069}'], "")
}

#[test]
fn preview_cancel_and_confirm_preserve_a_single_lot() {
    let german = Language::German;
    let overview = page(german, TrackPage::Overview);
    assert!(overview.contains("Gesamtbestand"));
    assert!(overview.contains("Noch nicht zugeordnet"));
    assert_eq!(overview.matches("<dd>10</dd>").count(), 2);
    assert!(overview.contains("<dd>20</dd>"));
    assert!(overview.contains("<dd>0</dd>"));
    assert!(!overview.contains("<form"));
    let preview = page(german, TrackPage::Review(Direction::ToB, 3));
    assert!(preview.contains("10 → 7"));
    assert!(preview.contains("10 → 13"));
    assert!(preview.contains("href=\"de-DE-tracks.html#transfer\""));
    assert!(preview.contains("action=\"de-DE-tracks-ab-3-done.html#result\""));
    assert!(preview.contains("Umbuchung bestätigen"));
    let result = page(german, TrackPage::Result(Direction::ToB, 3));
    for count in [20, 7, 13, 0] {
        assert!(result.contains(&format!("<dd>{count}</dd>")));
    }
    assert_eq!(page(german, TrackPage::Overview), overview);
}

#[test]
fn each_quantity_and_direction_has_a_closed_bilingual_route() {
    for state in TrackPage::all() {
        for language in Language::ALL {
            let html = page(language, state);
            for choice in Language::ALL {
                assert!(html.contains(&format!("href=\"{}\"", state.name(choice))));
            }
            assert!(!html.contains("<script"));
            assert!(!html.contains("https:"));
            assert_eq!(
                html.contains("<form"),
                matches!(state, TrackPage::Review(..))
            );
        }
    }

    for direction in [Direction::ToA, Direction::ToB] {
        for count in 1..=10 {
            let html = page(Language::English, TrackPage::Result(direction, count));
            let (a, b) = match direction {
                Direction::ToA => (10 + count, 10 - count),
                Direction::ToB => (10 - count, 10 + count),
            };
            let preview = page(Language::English, TrackPage::Review(direction, count));
            assert!(preview.contains(&format!("<dt>Box A</dt><dd>10 → {a}</dd>")));
            assert!(preview.contains(&format!("<dt>Box B</dt><dd>10 → {b}</dd>")));
            assert!(html.contains(&format!("<dt>Box A</dt><dd>{a}</dd>")));
            assert!(html.contains(&format!("<dt>Box B</dt><dd>{b}</dd>")));
        }
        for count in [0, 11] {
            assert!(
                track_view::render(Language::English, TrackPage::Review(direction, count)).is_err()
            );
        }
    }
}

#[test]
fn every_amount_links_to_its_own_review_and_confirmation() {
    for language in Language::ALL {
        for direction in Direction::ALL {
            let options = page(language, TrackPage::Choose(direction));
            for count in 1..=10 {
                let review = TrackPage::Review(direction, count);
                let name = review.name(language);
                let label = match (language, count) {
                    (Language::English, 1) => "One track".to_owned(),
                    (Language::German, 1) => "Ein Gleis".to_owned(),
                    (Language::English, n) => format!("{n} tracks"),
                    (Language::German, n) => format!("{n} Gleise"),
                };
                assert!(options.contains(&format!(r#"href="{name}#result">{label}</a>"#)));
                let preview = page(language, review);
                assert!(preview.contains(&format!(r#"<p id="amount">{label}</p>"#)));
                let result = TrackPage::Result(direction, count).name(language);
                assert!(preview.contains(&format!(r#"action="{result}#result""#)));
            }
        }
    }
}
