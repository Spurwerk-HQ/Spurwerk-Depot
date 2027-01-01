// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Exercises the ordinary and paired fields of the isolated gallery.

#![no_main]

#[path = "../../crates/gallery/src/fields.rs"]
mod fields;

use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    let valid = |part: &[u8], limit| {
        part.len() <= limit
            && std::str::from_utf8(part).is_ok_and(|s| !s.chars().any(char::is_control))
    };
    let single = fields::single(bytes, fields::VALUE_BYTES);
    assert_eq!(single.is_ok(), valid(bytes, 256));
    if let Ok(value) = single {
        assert_eq!(value.as_bytes(), bytes);
    }
    let mut stream = bytes;
    let pair = fields::pair(&mut stream);
    let mut parts = bytes.splitn(3, |b| *b == 0);
    match (parts.next(), parts.next(), parts.next()) {
        (Some(action), Some(value), Some(tail)) if valid(action, 32) && valid(value, 256) => {
            assert!(matches!(
                pair,
                Ok((a, v)) if a.as_bytes() == action && v.as_bytes() == value
            ));
            assert_eq!(stream, tail);
        }
        _ => assert!(pair.is_err()),
    }
});
