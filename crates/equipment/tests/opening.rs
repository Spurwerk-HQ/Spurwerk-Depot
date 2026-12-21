// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Required cross-sections for the synthetic T03 and T08 vehicle.

#![cfg(test)]

use spwk_depot_equipment::api::{self, Offset, OpeningError, OpeningSection};

fn section(height: u64, left: u64, right: u64, width: u64) -> OpeningSection {
    OpeningSection {
        above_rail: Offset::from_micrometres(height),
        left: Offset::from_micrometres(left),
        right: Offset::from_micrometres(right),
        width: Offset::from_micrometres(width),
    }
}

#[test]
fn separate_openings_may_use_the_same_height_with_different_offsets() {
    let straight = section(30_000, 20_000, 20_000, 40_000);
    let curve = section(30_000, 24_000, 22_000, 46_000);
    for profile in [straight, straight, straight, curve] {
        assert_eq!(api::check_opening(&[profile]), Ok(()));
    }
}

#[test]
fn every_reported_width_includes_both_offsets_exactly_once() {
    let first = section(0, 0, 20_000, 20_000);
    for width in [41_000, 39_999, 40_001] {
        let wrong = section(30_000, 20_000, 20_000, width);
        assert_eq!(
            api::check_opening(&[first, wrong]),
            Err(OpeningError::Width)
        );
    }
    let precise = section(30_000, 20_001, 20_000, 40_001);
    assert_eq!(api::check_opening(&[first, precise]), Ok(()));
    assert_eq!(precise.left.as_micrometres(), 20_001);
}

#[test]
fn a_micrometre_distinguishes_ordered_levels_from_duplicates() {
    let first = section(30_000, 20_001, 20_000, 40_001);
    for height in [30_000, 29_999] {
        let next = section(height, 20_001, 20_000, 40_001);
        assert_eq!(
            api::check_opening(&[first, next]),
            Err(OpeningError::HeightOrder)
        );
    }
    let next = section(30_001, 20_001, 20_000, 40_001);
    assert_eq!(api::check_opening(&[first, next]), Ok(()));
}

#[test]
fn section_count_is_bounded_per_opening() {
    let levels: Vec<_> = (0..65).map(|height| section(height, 10, 0, 10)).collect();
    assert_eq!(api::check_opening(&[]), Err(OpeningError::SectionCount));
    assert_eq!(api::check_opening(&levels[..64]), Ok(()));
    assert_eq!(api::check_opening(&levels), Err(OpeningError::SectionCount));
}

#[test]
fn widths_cannot_wrap_to_match_a_small_value() {
    let wide = section(0, 999_999_999_998, 1, 999_999_999_999);
    assert_eq!(api::check_opening(&[wide]), Ok(()));
    let overflow = section(1, u64::MAX, 2, 1);
    assert_eq!(api::check_opening(&[overflow]), Err(OpeningError::Width));
}

#[test]
fn a_single_bad_section_rejects_the_whole_opening_at_every_position() {
    const LIMIT: usize = 64;
    let mut profile: Vec<_> = (0..LIMIT)
        .map(|index| section(u64::try_from(index).expect("height"), 1, 1, 2))
        .collect();
    for index in 0..LIMIT {
        let original = profile[index];
        let height = original.above_rail.as_micrometres();
        profile[index] = section(height, 1, 1, 3);
        assert_eq!(api::check_opening(&profile), Err(OpeningError::Width));
        if index > 0 {
            profile[index] = section(height - 1, 1, 1, 2);
            assert_eq!(api::check_opening(&profile), Err(OpeningError::HeightOrder));
        }
        profile[index] = original;
    }
    assert_eq!(api::check_opening(&profile), Ok(()));
}
