// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Coupling field examples and boundary checks.

#![cfg(test)]

use spwk_depot_equipment::api::{DecimalMark, EntryError, Length, LengthError};

use DecimalMark::{Comma, Point};

#[test]
fn the_largest_exchange_decimal_is_exact_in_both_languages() {
    for (mark, field) in [
        (Point, "999999999.999 mm"),
        (Comma, "999999999,999"),
        (Point, "999999999999/25400 in"),
    ] {
        let length = Length::parse_entry(field, mark).expect("valid upper bound");
        assert_eq!(length.millimetre_parts(), (999_999_999, 999));
        let next = Length::from_micrometres(1).expect("one micrometre");
        assert_eq!(length.checked_add(next), None);
    }
}

#[test]
fn accepts_local_decimals_and_unambiguous_ratios_exactly() {
    for (mark, field, expected) in [
        (Comma, "208,125 mm", 208_125),
        (Point, "208.125mm", 208_125),
        (Comma, " 000208,125000000000000000000 mm ", 208_125),
        (Point, "1 in", 25_400),
        (Comma, "0,5in", 12_700),
        (Comma, "3/4 in", 19_050),
        (Point, "3/4", 750),
        (Point, "1/1000 mm", 1),
        (Comma, "4294967,295", 4_294_967_295),
        (Point, "4294967.296", 4_294_967_296),
        (
            Point,
            "18446744073709551615/18446744073709551615 in",
            25_400,
        ),
    ] {
        let length = Length::parse_entry(field, mark).unwrap();
        assert_eq!(length.as_micrometres(), expected, "{field}");
    }
}

#[test]
fn rejects_partial_input_wrong_decimal_marks_and_unsupported_units() {
    for field in [
        "",
        " ",
        "mm",
        ".1",
        "1.",
        "1,23",
        "1.2.3",
        "+5",
        "-1",
        "2e5",
        "1 2",
        "1 mm in",
        "3 in extra",
        "5 cm",
        "1\n",
        "1\tmm",
        "1/2/3",
        "2.5/5",
        "1/",
        "/2",
        "2/3.5",
        "NaN",
        "５",
        "3\u{0}in",
    ] {
        assert_eq!(
            Length::parse_entry(field, Point),
            Err(EntryError::Syntax),
            "{field:?}"
        );
    }
    assert_eq!(
        Length::parse_entry("208.125 mm", Comma),
        Err(EntryError::Syntax)
    );
}

#[test]
fn distinguishes_invalid_precision_size_and_range_without_truncating() {
    for (field, error) in [
        ("1/0 in", LengthError::ZeroDenominator),
        ("1/3 in", LengthError::Inexact),
        ("0.0001 mm", LengthError::Inexact),
        ("0.00001 in", LengthError::Inexact),
        ("0", LengthError::OutOfRange),
        ("1000000000", LengthError::OutOfRange),
    ] {
        assert_eq!(
            Length::parse_entry(field, Point),
            Err(EntryError::Length(error))
        );
    }
    let full = format!("{:064}", 1);
    assert_eq!(
        Length::parse_entry(&full, Point).unwrap().as_micrometres(),
        1_000
    );
    assert_eq!(
        Length::parse_entry(&(full + "0"), Point),
        Err(EntryError::TooLong)
    );
    assert_eq!(
        Length::parse_entry("18446744073709551616/1", Point),
        Err(EntryError::RatioLimit)
    );
}

#[test]
fn detects_overflow_in_each_ratio_component_before_conversion() {
    for input in [
        "0.00000000000000000001",
        "2.0000000000000000001",
        "1.8446744073709551616",
        "1/18446744073709551616",
    ] {
        assert_eq!(
            Length::parse_entry(input, Point),
            Err(EntryError::RatioLimit)
        );
    }
}

#[test]
fn the_limit_applies_to_the_original_bytes_before_trimming() {
    let full = format!("{:64}", "1");
    assert_eq!(
        Length::parse_entry(&full, Point),
        Ok(Length::from_millimetres(1).unwrap())
    );
    for input in [full + " ", format!("{:63}µ", "1")] {
        assert_eq!(input.len(), Length::ENTRY_BYTES + 1);
        assert_eq!(Length::parse_entry(&input, Point), Err(EntryError::TooLong));
    }
}

#[test]
fn every_micrometre_offset_round_trips_at_both_ends_of_the_range() {
    for whole in [0_u64, 208, 4_294_967, 999_999_999] {
        for fraction in 0..1_000_u64 {
            let Some(expected) = (whole * 1_000)
                .checked_add(fraction)
                .and_then(Length::from_micrometres)
            else {
                continue;
            };
            for (separator, mark) in [('.', Point), (',', Comma)] {
                let field = format!("{whole}{separator}{fraction:03} mm");
                assert_eq!(Length::parse_entry(&field, mark), Ok(expected));
            }
        }
    }
}
