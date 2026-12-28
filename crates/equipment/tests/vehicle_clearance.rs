// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Synthetic RAIL-01 and RAIL-05 equipment for the T03 and T08 scenarios.

#![cfg(test)]

use spwk_depot_equipment::api::{
    Bend, ClearanceError, LateralProfile, Length, Margin, Measurement, Pantograph, PantographDrive,
    Position, Source, Track, VehicleDimensions, VehicleEquipment,
};

fn mm(value: u32) -> Length {
    Length::from_millimetres(u64::from(value)).expect("fixture length")
}

fn measured(value: u32) -> Measurement {
    Measurement::Known {
        length: mm(value),
        source: Source::Measured,
    }
}

fn locomotive() -> VehicleDimensions {
    VehicleDimensions {
        over_buffers: measured(200),
        over_couplings: measured(208),
        maximum_width: measured(36),
        running_height: measured(48),
        pantograph: Pantograph::Fitted {
            working_height: measured(63),
            contact_wire_height: measured(63),
            fully_extended_height: measured(70),
        },
    }
}

#[test]
fn dimensions_retain_sub_millimetre_precision_and_reject_invalid_lengths() {
    let measured = Length::from_micrometres(208_125).unwrap();
    assert_eq!(measured.as_micrometres(), 208_125);
    assert_eq!(measured.whole_millimetres(), None);
    assert_eq!(mm(208).whole_millimetres(), Some(208));
    assert_eq!(
        Length::from_millimetres(208),
        Length::from_micrometres(208_000)
    );
    assert_eq!(Length::from_micrometres(0), None);
    assert_eq!(Length::from_millimetres(u64::MAX), None);
}

#[test]
fn powered_pantograph_search_requires_a_confirmed_drive() {
    let drives = [
        PantographDrive::Prepared,
        PantographDrive::Absent,
        PantographDrive::Fitted,
        PantographDrive::Unknown,
    ];
    let mut fitted = drives.into_iter().filter(|drive| drive.is_fitted());
    assert_eq!(fitted.next(), Some(PantographDrive::Fitted));
    assert_eq!(fitted.next(), None);
}

#[test]
fn coupling_change_preserves_sibling_and_other_measurements() {
    let article = locomotive();
    let sibling = VehicleEquipment {
        pantograph_drive: PantographDrive::Fitted,
        coupling_override: None,
    };
    let modified = VehicleEquipment {
        coupling_override: Some(measured(212)),
        ..sibling
    };
    assert_eq!(modified.over_couplings(&article), measured(212));
    assert_eq!(sibling.over_couplings(&article), measured(208));
    assert_eq!(article.over_couplings, measured(208));
    assert_eq!(article.over_buffers, measured(200));
    assert_eq!(article.maximum_width, measured(36));
    assert_eq!(article.height(Position::Lowered), measured(48));
    assert_eq!(article.height(Position::Working), measured(63));
    assert_eq!(article.height(Position::FullyExtended), measured(70));
}

#[test]
fn catalogue_changes_preserve_an_individual_measurement_and_its_source() {
    let mut article = locomotive();
    let sibling = VehicleEquipment::default();
    let measured_length = Measurement::Known {
        length: Length::from_micrometres(208_125).unwrap(),
        source: Source::Measured,
    };
    let mut item = VehicleEquipment {
        coupling_override: Some(measured_length),
        ..sibling
    };
    assert_eq!(item.over_couplings(&article), measured_length);
    article.over_couplings = Measurement::Known {
        length: mm(209),
        source: Source::Manufacturer,
    };
    assert_eq!(sibling.over_couplings(&article), article.over_couplings);
    assert_eq!(item.over_couplings(&article), measured_length);
    item.coupling_override = None;
    assert_eq!(item.over_couplings(&article), article.over_couplings);
}

#[test]
fn explicit_unknown_and_inapplicable_coupling_lengths_mask_the_article_value() {
    let article = locomotive();
    for state in [Measurement::Unknown, Measurement::Inapplicable] {
        let item = VehicleEquipment {
            coupling_override: Some(state),
            ..VehicleEquipment::default()
        };
        assert_eq!(item.over_couplings(&article), state);
        assert_eq!(item.pantograph_drive, PantographDrive::Unknown);
    }
}

#[test]
fn required_heights_add_the_upper_margin_once_and_keep_physical_heights() {
    let vehicle = locomotive();
    for (position, expected) in [
        (Position::Lowered, 50),
        (Position::Working, 65),
        (Position::FullyExtended, 72),
    ] {
        assert_eq!(
            vehicle.required_height(position, Margin::Extra(mm(2))),
            Ok(mm(expected)),
        );
    }
    assert_eq!(
        vehicle.required_height(Position::Working, Margin::None),
        Ok(mm(63))
    );
}

#[test]
fn track_profiles_preserve_each_side_and_only_apply_to_the_recorded_curve() {
    let straight = LateralProfile {
        track: Track::Straight,
        left: mm(20),
        right: mm(20),
    };
    let curve = LateralProfile {
        track: Track::Curve {
            radius: mm(500),
            direction: Bend::Left,
        },
        left: mm(24),
        right: mm(22),
    };
    assert_eq!(straight.width_for(Track::Straight), Ok(mm(40)));
    assert_eq!(curve.width_for(curve.track), Ok(mm(46)));
    assert_eq!(
        straight.width_for(curve.track),
        Err(ClearanceError::Unknown)
    );
    for track in [
        Track::Straight,
        Track::Curve {
            radius: mm(500),
            direction: Bend::Right,
        },
        Track::Curve {
            radius: mm(501),
            direction: Bend::Left,
        },
    ] {
        assert_eq!(curve.width_for(track), Err(ClearanceError::Unknown));
    }
}

#[test]
fn unfitted_and_unknown_pantographs_do_not_imply_a_raised_height() {
    let wagon = VehicleDimensions {
        over_buffers: Measurement::Inapplicable,
        over_couplings: measured(124),
        maximum_width: Measurement::Unknown,
        running_height: measured(38),
        pantograph: Pantograph::NoneFitted,
    };
    assert_eq!(wagon.height(Position::Lowered), measured(38));
    assert_eq!(
        wagon.required_height(Position::Working, Margin::Extra(mm(2))),
        Err(ClearanceError::Inapplicable),
    );
    let uninspected = VehicleDimensions {
        pantograph: Pantograph::Unknown,
        ..wagon
    };
    assert_eq!(
        uninspected.required_height(Position::FullyExtended, Margin::None),
        Err(ClearanceError::Unknown),
    );
}

#[test]
fn contact_wire_height_never_substitutes_for_the_working_measurement() {
    let vehicle = VehicleDimensions {
        pantograph: Pantograph::Fitted {
            working_height: Measurement::Unknown,
            contact_wire_height: measured(63),
            fully_extended_height: measured(70),
        },
        ..locomotive()
    };
    assert_eq!(
        vehicle.required_height(Position::Working, Margin::None),
        Err(ClearanceError::Unknown),
    );
    assert_eq!(vehicle.height(Position::FullyExtended), measured(70));
}

#[test]
fn unrepresentable_openings_fail_in_both_axes() {
    let maximum = Length::from_micrometres(Length::MAX_MICROMETRES).expect("maximum");
    let profile = LateralProfile {
        track: Track::Straight,
        left: maximum,
        right: mm(1),
    };
    assert_eq!(
        profile.width_for(Track::Straight),
        Err(ClearanceError::Overflow)
    );
    assert_eq!(
        locomotive().required_height(Position::Lowered, Margin::Extra(maximum)),
        Err(ClearanceError::Overflow),
    );
}

#[test]
fn side_offsets_sum_exactly_up_to_the_largest_representable_width() {
    for left in [
        1,
        21_875,
        24_000,
        Length::MAX_MICROMETRES / 2,
        Length::MAX_MICROMETRES - 1,
    ] {
        let profile = LateralProfile {
            track: Track::Straight,
            left: Length::from_micrometres(left).unwrap(),
            right: Length::from_micrometres(Length::MAX_MICROMETRES - left).unwrap(),
        };
        let width = profile.width_for(Track::Straight).unwrap();
        assert_eq!(width.as_micrometres(), Length::MAX_MICROMETRES);
    }
}
