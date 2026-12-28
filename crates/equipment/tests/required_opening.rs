// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Selection of a recorded T03 opening for the T08 vehicle.

#![cfg(test)]

use spwk_depot_equipment::api::{
    AllowanceStatus, Bend, CurveAllowances, Length, Offset, OpeningContext, OpeningError,
    OpeningPosition, OpeningSection, Position, RequiredOpening, Track, ViewingDirection,
};

const RADIUS: u64 = 500_000;
const LEVEL: OpeningSection = OpeningSection {
    above_rail: Offset::from_micrometres(30_000),
    left: Offset::from_micrometres(18_001),
    right: Offset::from_micrometres(15_002),
    width: Offset::from_micrometres(33_003),
};
const ALLOWANCES: CurveAllowances = CurveAllowances {
    inward: Offset::from_micrometres(4_000),
    outward: Offset::from_micrometres(2_000),
    status: AllowanceStatus::Separate,
};

fn curve(radius: u64, direction: Bend) -> Track {
    Track::Curve {
        radius: Length::from_micrometres(radius).expect("positive fixture radius"),
        direction,
    }
}

fn contexts() -> Vec<OpeningContext<'static>> {
    let mut contexts = Vec::new();
    for configuration in ["H0-01", "H0-1"] {
        for position in [
            OpeningPosition::NoPantograph,
            OpeningPosition::Fitted(Position::Lowered),
            OpeningPosition::Fitted(Position::Working),
            OpeningPosition::Fitted(Position::FullyExtended),
        ] {
            for view in [ViewingDirection::AToB, ViewingDirection::BToA] {
                for track in [
                    Track::Straight,
                    curve(RADIUS, Bend::Left),
                    curve(RADIUS, Bend::Right),
                    curve(RADIUS + 1, Bend::Left),
                ] {
                    contexts.push(OpeningContext {
                        configuration,
                        position,
                        view,
                        track,
                    });
                }
            }
        }
    }
    contexts
}

#[test]
fn only_the_exact_recorded_context_supplies_sections() {
    let cases = contexts();
    assert_eq!(cases.len(), 64);
    for (record, &context) in cases.iter().enumerate() {
        let allowances = (context.track != Track::Straight).then_some(ALLOWANCES);
        let opening = RequiredOpening::from_report(context, &[LEVEL], allowances)
            .expect("valid section and track");
        for (request, &selected) in cases.iter().enumerate() {
            assert_eq!(
                opening.sections_for(selected).is_some(),
                record == request,
                "recorded {context:?}, requested {selected:?}"
            );
        }
    }
}

#[test]
fn a_bend_is_relative_to_the_recorded_view_even_when_looking_from_end_b() {
    let source = [LEVEL];
    for context in contexts() {
        let (left, right, width) = match context.track {
            Track::Straight => (18_001, 15_002, 33_003),
            Track::Curve { direction, .. } => match direction {
                Bend::Left => (22_001, 17_002, 39_003),
                Bend::Right => (20_001, 19_002, 39_003),
            },
            _ => panic!("missing expected offsets for {context:?}"),
        };
        let expected = [OpeningSection {
            above_rail: LEVEL.above_rail,
            left: Offset::from_micrometres(left),
            right: Offset::from_micrometres(right),
            width: Offset::from_micrometres(width),
        }];
        let curved = context.track != Track::Straight;
        let opening = RequiredOpening::from_report(context, &source, curved.then_some(ALLOWANCES))
            .expect("valid separate allowances");
        assert_eq!(opening.sections_for(context), Some(expected.as_slice()));
        let included = CurveAllowances {
            status: AllowanceStatus::Included,
            ..ALLOWANCES
        };
        let reported = RequiredOpening::from_report(context, &expected, curved.then_some(included))
            .expect("valid inclusive offsets");
        assert_eq!(reported, opening);
    }
    assert_eq!(source, [LEVEL]);
}

#[test]
fn the_largest_radius_is_distinct_from_its_neighbour() {
    let context = OpeningContext {
        configuration: "H0-01",
        position: OpeningPosition::NoPantograph,
        view: ViewingDirection::AToB,
        track: curve(999_999_999_999, Bend::Left),
    };
    let opening =
        RequiredOpening::from_report(context, &[LEVEL], Some(ALLOWANCES)).expect("maximum radius");
    assert!(opening.sections_for(context).is_some());
    let adjacent = OpeningContext {
        track: curve(999_999_999_998, Bend::Left),
        ..context
    };
    assert!(opening.sections_for(adjacent).is_none());
}

#[test]
fn reject_missing_or_spurious_allowances_and_invalid_sections() {
    for context in contexts() {
        let straight = context.track == Track::Straight;
        assert_eq!(
            RequiredOpening::from_report(context, &[LEVEL], straight.then_some(ALLOWANCES)),
            Err(OpeningError::TrackAllowances)
        );
        assert_eq!(
            RequiredOpening::from_report(
                context,
                &[LEVEL, LEVEL],
                (!straight).then_some(ALLOWANCES)
            ),
            Err(OpeningError::HeightOrder)
        );
    }
}
