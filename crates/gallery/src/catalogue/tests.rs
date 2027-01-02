// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Translation catalogue parity and context.

use std::collections::BTreeSet;

use super::Language;

#[test]
fn catalogues_have_matching_keys_and_context_for_translators() {
    let keys = Language::ALL.map(|language| {
        let mut messages = BTreeSet::new();
        let mut previous = "";
        for line in language.resource().lines() {
            if let Some((id, _)) = line.split_once(" = ")
                && !id.starts_with(char::is_whitespace)
                && !id.starts_with('#')
            {
                if language == Language::English {
                    assert!(previous.starts_with("# "), "missing context for {id}");
                }
                assert!(messages.insert(id));
            }
            previous = line;
        }
        messages
    });
    let [english, german] = keys;
    assert!(!english.is_empty());
    assert_eq!(english, german);
}
