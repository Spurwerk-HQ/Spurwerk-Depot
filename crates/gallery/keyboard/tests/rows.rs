// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Table behaviour without the browser runtime.

#[path = "../src/navigation.rs"]
mod navigation;

use navigation::{Cursor, Motion};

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
