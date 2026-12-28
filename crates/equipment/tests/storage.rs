// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! LOC-04 length and occupancy checks for the T05 rehearsal.

#![cfg(test)]

use spwk_depot_equipment::api::{Compartment, Length, Margin, Measurement, Source, StorageFit};

fn measured(mm: u64) -> Measurement {
    Measurement::Known {
        length: Length::from_millimetres(mm).unwrap(),
        source: Source::Measured,
    }
}

#[test]
fn shared_space_warns_about_two_266_mm_vehicles_in_530_mm_before_spacers() {
    let occupants = [measured(266)];
    let space = Compartment::Shared(&occupants);
    assert_eq!(
        space.assess(measured(530), measured(266), Margin::None),
        StorageFit::Overlength {
            minimum: Length::from_millimetres(532).unwrap(),
            usable: Length::from_millimetres(530).unwrap(),
        }
    );
    assert_eq!(
        space.assess(measured(532), measured(266), Margin::None),
        StorageFit::Fits
    );
    let extra = Margin::Extra(Length::from_micrometres(1).unwrap());
    assert_eq!(
        space.assess(measured(532), measured(266), extra),
        StorageFit::Overlength {
            minimum: Length::from_micrometres(532_001).unwrap(),
            usable: Length::from_millimetres(532).unwrap(),
        }
    );
}

#[test]
fn occupancy_blocks_even_when_length_information_is_missing() {
    for size in [
        measured(530),
        Measurement::Unknown,
        Measurement::Inapplicable,
    ] {
        assert_eq!(
            Compartment::Occupied.assess(size, measured(124), Margin::None),
            StorageFit::Occupied
        );
    }
    assert_eq!(
        Compartment::Vacant.assess(measured(124), measured(124), Margin::None),
        StorageFit::Fits
    );
}

#[test]
fn missing_values_never_prove_a_fit_or_hide_a_known_shortfall() {
    for missing in [Measurement::Unknown, Measurement::Inapplicable] {
        for (usable, incoming) in [(missing, measured(124)), (measured(530), missing)] {
            assert_eq!(
                Compartment::Vacant.assess(usable, incoming, Margin::None),
                StorageFit::Unknown
            );
        }
        for vehicles in [[missing, measured(266)], [measured(266), missing]] {
            let space = Compartment::Shared(&vehicles);
            assert_eq!(
                space.assess(measured(532), measured(266), Margin::None),
                StorageFit::Unknown
            );
            assert!(matches!(
                space.assess(measured(530), measured(266), Margin::None),
                StorageFit::Overlength { .. }
            ));
        }
    }
}

#[test]
fn rejects_an_unrepresentable_total_instead_of_wrapping_into_a_free_place() {
    let longest = Measurement::Known {
        length: Length::from_micrometres(Length::MAX_MICROMETRES).expect("upper bound"),
        source: Source::Measured,
    };
    let partial = measured(999_999_999);
    let last = Length::from_micrometres(999).expect("remaining micrometres");
    let usable = Compartment::Vacant;
    assert_eq!(
        usable.assess(longest, partial, Margin::Extra(last)),
        StorageFit::Fits
    );
    let one_mm = Length::from_millimetres(1).expect("one millimetre");
    assert_eq!(
        usable.assess(longest, partial, Margin::Extra(one_mm)),
        StorageFit::Overflow
    );
    assert_eq!(
        Compartment::Shared(&[longest]).assess(measured(530), measured(1), Margin::None),
        StorageFit::Overflow
    );
}
