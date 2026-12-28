// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Selection of a recorded T03 opening for the T08 vehicle.

#![cfg(test)]

use spwk_depot_equipment::api::{
    AllowanceStatus, Bend, CurveAllowances, Length, Offset, OpeningContext, OpeningError,
    OpeningHeight, OpeningMargins, OpeningOrigin, OpeningPosition, OpeningReport, OpeningSection,
    Position, RequiredOpening, Source, Track, ViewingDirection,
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

fn report<'a>(
    context: OpeningContext<'a>,
    sections: &'a [OpeningSection],
    allowances: Option<CurveAllowances>,
) -> OpeningReport<'a> {
    OpeningReport {
        context,
        sections,
        allowances,
        origin: OpeningOrigin::Article,
        source: Source::Manufacturer,
        height: OpeningHeight::Unknown,
        margins: OpeningMargins {
            above: Offset::from_micrometres(2_000),
            left: Offset::from_micrometres(1_001),
            right: Offset::from_micrometres(1_002),
        },
    }
}

fn expected_offsets(track: Track) -> [(u64, u64); 2] {
    match track {
        Track::Straight => [(18_001, 15_002), (15_002, 18_001)],
        Track::Curve { direction, .. } => match direction {
            Bend::Left => [(22_001, 17_002), (19_002, 20_001)],
            Bend::Right => [(20_001, 19_002), (17_002, 22_001)],
        },
        _ => panic!("missing offsets for {track:?}"),
    }
}

fn check_reopened(original: OpeningReport<'_>) {
    let checked = RequiredOpening::from_report(original).expect("valid report");
    assert_eq!(checked.report(), &original);
    let reopened = RequiredOpening::from_report(*checked.report()).expect("same report");
    assert_eq!(reopened, checked);
    let profile = reopened
        .profile_for(original.context)
        .expect("matching context");
    assert_eq!(profile.height, original.height);
    let expected = expected_offsets(original.context.track);
    assert_eq!(profile.sections.len(), expected.len());
    for ((result, level), (left, right)) in
        profile.sections.iter().zip(original.sections).zip(expected)
    {
        assert_eq!(result.above_rail, level.above_rail);
        assert_eq!(result.left.as_micrometres(), left);
        assert_eq!(result.right.as_micrometres(), right);
        assert_eq!(result.width.as_micrometres(), left + right);
    }
}

#[test]
fn the_original_profile_survives_derivation_and_reopening() {
    let second = OpeningSection {
        above_rail: Offset::from_micrometres(40_001),
        left: LEVEL.right,
        right: LEVEL.left,
        ..LEVEL
    };
    let levels = [LEVEL, second];
    let known = OpeningHeight::Known(Length::from_millimetres(65).expect("fixture height"));
    for context in contexts() {
        let allowances = (context.track != Track::Straight).then_some(ALLOWANCES);
        for source in [Source::Measured, Source::Manufacturer, Source::Estimate] {
            for origin in [OpeningOrigin::Article, OpeningOrigin::Individual] {
                for height in [known, OpeningHeight::Unknown, OpeningHeight::Inapplicable] {
                    let original = OpeningReport {
                        source,
                        origin,
                        height,
                        ..report(context, &levels, allowances)
                    };
                    check_reopened(original);
                }
            }
        }
    }
}

#[test]
fn a_report_bounds_each_offset_even_when_already_included() {
    let context = OpeningContext {
        configuration: "H0-01",
        position: OpeningPosition::Fitted(Position::Working),
        view: ViewingDirection::BToA,
        track: curve(RADIUS, Bend::Right),
    };
    let max = Offset::from_micrometres(Length::MAX_MICROMETRES);
    let zero = Offset::from_micrometres(0);
    let excessive = Offset::from_micrometres(Length::MAX_MICROMETRES + 1);
    let levels = [
        LEVEL,
        OpeningSection {
            above_rail: max,
            left: max,
            right: zero,
            width: max,
        },
    ];
    let curve = CurveAllowances {
        inward: max,
        outward: max,
        status: AllowanceStatus::Included,
    };
    let margins = OpeningMargins {
        above: max,
        left: zero,
        right: max,
    };
    let original = OpeningReport {
        margins,
        ..report(context, &levels, Some(curve))
    };
    let checked = RequiredOpening::from_report(original).expect("inclusive maximum");
    assert_eq!(checked.report(), &original);
    assert_eq!(
        checked
            .profile_for(context)
            .expect("inclusive profile")
            .sections,
        levels
    );
    for invalid in [
        OpeningMargins {
            above: excessive,
            ..margins
        },
        OpeningMargins {
            left: excessive,
            ..margins
        },
        OpeningMargins {
            right: excessive,
            ..margins
        },
    ] {
        assert_eq!(
            RequiredOpening::from_report(OpeningReport {
                margins: invalid,
                ..original
            }),
            Err(OpeningError::ReportedRange)
        );
    }
    for invalid in [
        CurveAllowances {
            inward: excessive,
            ..curve
        },
        CurveAllowances {
            outward: excessive,
            ..curve
        },
    ] {
        assert_eq!(
            RequiredOpening::from_report(OpeningReport {
                allowances: Some(invalid),
                ..original
            }),
            Err(OpeningError::ReportedRange)
        );
    }
    for invalid in [
        OpeningSection {
            above_rail: excessive,
            ..levels[1]
        },
        OpeningSection {
            right: Offset::from_micrometres(1),
            width: excessive,
            ..levels[1]
        },
    ] {
        assert_eq!(
            RequiredOpening::from_report(OpeningReport {
                sections: &[LEVEL, invalid],
                ..original
            }),
            Err(OpeningError::ReportedRange)
        );
    }
}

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
        let opening = RequiredOpening::from_report(report(context, &[LEVEL], allowances))
            .expect("valid section and track");
        for (request, &selected) in cases.iter().enumerate() {
            assert_eq!(
                opening.profile_for(selected).is_some(),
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
        let [(left, right), _] = expected_offsets(context.track);
        let expected = [OpeningSection {
            above_rail: LEVEL.above_rail,
            left: Offset::from_micrometres(left),
            right: Offset::from_micrometres(right),
            width: Offset::from_micrometres(left + right),
        }];
        let curved = context.track != Track::Straight;
        let opening =
            RequiredOpening::from_report(report(context, &source, curved.then_some(ALLOWANCES)))
                .expect("valid separate allowances");
        assert_eq!(
            opening
                .profile_for(context)
                .expect("selected profile")
                .sections,
            expected
        );
        let included = CurveAllowances {
            status: AllowanceStatus::Included,
            ..ALLOWANCES
        };
        let inclusive = report(context, &expected, curved.then_some(included));
        let reported = RequiredOpening::from_report(inclusive).expect("valid inclusive offsets");
        assert_eq!(reported.report(), &inclusive);
        assert_eq!(reported.profile_for(context), opening.profile_for(context));
        if curved {
            assert_ne!(
                reported, opening,
                "separate and included reports must remain distinct"
            );
        }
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
    let opening = RequiredOpening::from_report(report(context, &[LEVEL], Some(ALLOWANCES)))
        .expect("maximum radius");
    assert!(opening.profile_for(context).is_some());
    let adjacent = OpeningContext {
        track: curve(999_999_999_998, Bend::Left),
        ..context
    };
    assert!(opening.profile_for(adjacent).is_none());
}

#[test]
fn reject_missing_or_spurious_allowances_and_invalid_sections() {
    for context in contexts() {
        let straight = context.track == Track::Straight;
        assert_eq!(
            RequiredOpening::from_report(report(context, &[LEVEL], straight.then_some(ALLOWANCES))),
            Err(OpeningError::TrackAllowances)
        );
        assert_eq!(
            RequiredOpening::from_report(report(
                context,
                &[LEVEL, LEVEL],
                (!straight).then_some(ALLOWANCES)
            )),
            Err(OpeningError::HeightOrder)
        );
    }
}
