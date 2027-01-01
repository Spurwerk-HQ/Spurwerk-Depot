// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Table behaviour without the browser runtime.

#[path = "../src/navigation.rs"]
mod navigation;

use navigation::{Cursor, Motion, Table};

fn number(query: &str) -> Option<usize> {
    ["H0-001", "H0-002", "H0-003", "H0-004"]
        .iter()
        .position(|value| value.starts_with(query) || value.ends_with(query))
}

#[test]
fn leaving_results_discards_the_query_and_anchor_even_on_fast_return() {
    let table = Table::default();
    table.update(|state| {
        assert_eq!(state.find("h", 10.0, number), Some(0));
        assert_eq!(
            state.cursor.travel(0, "ArrowDown", 4, 1, Motion::Extend),
            Some(1)
        );
    });
    table.leave();
    table.update(|state| {
        assert_eq!(
            state.cursor.travel(1, "ArrowDown", 4, 1, Motion::Extend),
            Some(2)
        );
        assert_eq!(state.cursor.selection(2), 1..=2);
        assert_eq!(state.find("0", 11.0, number), None);
    });
}

#[test]
fn focus_within_results_keeps_the_number_until_the_deadline() {
    let table = Table::default();
    table.update(|state| {
        assert_eq!(state.find("h", 10.0, number), Some(0));
    });
    table.update(|state| {
        assert_eq!(state.find("0", 1_010.0, number), Some(0));
        assert_eq!(state.find("-", 2_011.0, number), None);
        assert_eq!(state.find("4", 2_012.0, number), Some(3));
        state.clear_query();
        assert_eq!(state.find("0", 2_013.0, number), None);
    });
}

#[test]
fn shift_keeps_the_anchor_while_a_range_grows_and_shrinks() {
    let mut cursor = Cursor::default();
    assert_eq!(cursor.travel(1, "ArrowDown", 5, 2, Motion::Extend), Some(2));
    for key in ["Shift", "Control", "Meta"] {
        assert!(navigation::modifier(key));
    }
    assert_eq!(cursor.travel(2, "End", 5, 2, Motion::Extend), Some(4));
    assert_eq!(cursor.selection(4), 1..=4);
    assert_eq!(cursor.travel(4, "PageUp", 5, 2, Motion::Extend), Some(2));
    assert_eq!(cursor.selection(2), 1..=2);
    assert_eq!(cursor.travel(2, "Home", 5, 2, Motion::Focus), Some(0));
    assert_eq!(cursor.selection(0), 0..=0);
}

#[test]
fn move_only_within_the_visible_order_and_leave_other_controls_alone() {
    let mut cursor = Cursor::default();
    for (key, from, expected) in [
        ("ArrowLeft", 0, 0),
        ("ArrowRight", 3, 3),
        ("ArrowUp", 3, 2),
        ("ArrowDown", 0, 1),
        ("PageDown", 2, 3),
        ("PageUp", 0, 0),
    ] {
        assert!(!navigation::modifier(key));
        assert_eq!(
            cursor.travel(from, key, 4, 2, Motion::Focus),
            Some(expected)
        );
    }
    for key in ["Tab", "Enter", "Delete", "F6"] {
        assert_eq!(cursor.travel(1, key, 4, 2, Motion::Focus), None);
    }
    assert_eq!(cursor.travel(0, "Home", 0, 2, Motion::Focus), None);
    assert_eq!(cursor.travel(1, "PageUp", 3, 0, Motion::Focus), Some(0));
}
