// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Exact conversions for the UI-01 coupling length field.

#![cfg(test)]

use spwk_depot_equipment::api::{Length, LengthError, LengthUnit};

#[test]
fn converts_exact_metric_and_imperial_ratios_without_intermediate_rounding() {
    for (unit, numerator, denominator, expected) in [
        (LengthUnit::Millimetre, 208_125, 1_000, 208_125),
        (LengthUnit::Millimetre, 1, 1_000, 1),
        (LengthUnit::Inch, 1, 1, 25_400),
        (LengthUnit::Inch, 3, 4, 19_050),
        (LengthUnit::Inch, 5, 2, 63_500),
        (LengthUnit::Inch, u64::MAX, u64::MAX, 25_400),
        (LengthUnit::Millimetre, u64::from(u32::MAX), 1_000, u32::MAX),
    ] {
        let length = Length::from_fraction(numerator, denominator, unit).unwrap();
        assert_eq!(length.as_micrometres(), expected);
        assert_eq!(
            length.millimetre_parts(),
            (expected / 1_000, expected % 1_000)
        );
    }
}

#[test]
fn stepping_preserves_the_original_fraction_and_never_wraps_at_either_bound() {
    let smallest = Length::from_micrometres(1).unwrap();
    let largest = Length::from_micrometres(u32::MAX).unwrap();
    let measured = Length::from_micrometres(208_125).unwrap();
    for step in [100, 1_000] {
        let delta = Length::from_micrometres(step).unwrap();
        let longer = measured.checked_add(delta).unwrap();
        let shorter = measured.checked_sub(delta).unwrap();
        assert_eq!(longer.as_micrometres(), 208_125 + step);
        assert_eq!(shorter.as_micrometres(), 208_125 - step);
        assert_eq!(longer.checked_sub(delta), Some(measured));
        assert_eq!(shorter.checked_add(delta), Some(measured));
        assert_eq!(delta.checked_sub(delta), None);
        assert_eq!(smallest.checked_sub(delta), None);
        assert_eq!(largest.checked_add(delta), None);
    }
}

#[test]
fn distinguishes_undefined_inexact_and_out_of_range_lengths() {
    for (unit, numerator, denominator, reason) in [
        (LengthUnit::Inch, 1, 0, LengthError::ZeroDenominator),
        (LengthUnit::Inch, 1, 3, LengthError::Inexact),
        (LengthUnit::Millimetre, 1, 2_000, LengthError::Inexact),
        (LengthUnit::Millimetre, 0, 1, LengthError::OutOfRange),
        (LengthUnit::Inch, u64::MAX, 1, LengthError::OutOfRange),
        (
            LengthUnit::Millimetre,
            u64::from(u32::MAX) + 1,
            1_000,
            LengthError::OutOfRange,
        ),
    ] {
        assert_eq!(
            Length::from_fraction(numerator, denominator, unit),
            Err(reason)
        );
    }
}
