// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Exercises exact length entry with synthetic text in either decimal convention.

#![no_main]

use libfuzzer_sys::fuzz_target;
use spwk_depot_equipment::api::{DecimalMark, EntryError, Length};

fuzz_target!(|bytes: &[u8]| {
    let Ok(input) = core::str::from_utf8(bytes) else {
        return;
    };
    for (mark, separator) in [(DecimalMark::Comma, ','), (DecimalMark::Point, '.')] {
        let result = Length::parse_entry(input, mark);
        if bytes.len() > Length::ENTRY_BYTES {
            assert_eq!(result, Err(EntryError::TooLong));
        }
        if let Ok(length) = result {
            let (whole, digits) = length.millimetre_parts();
            let metric = format!("{whole}{separator}{digits:03} mm");
            assert_eq!(Length::parse_entry(&metric, mark), Ok(length));
            let ratio = format!("{}/25400 in", length.as_micrometres());
            assert_eq!(Length::parse_entry(&ratio, mark), Ok(length));
        }
    }
});
