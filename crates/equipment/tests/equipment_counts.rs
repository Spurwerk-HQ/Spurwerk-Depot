// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! SYNC-01 equipment counts after authorisation and integer token checks.

#![cfg(test)]

use std::io::{self, Write as _};

use spwk_depot_equipment::api::{CountError, DecodedCounts, EquipmentCounts};

#[test]
fn keep_omitted_values_distinct_from_explicit_absence() {
    for axles in [None, Some(4)] {
        for bogies in [None, Some(0), Some(2)] {
            for traction_tyres in [None, Some(0), Some(1)] {
                let input = DecodedCounts {
                    axles,
                    bogies,
                    traction_tyres,
                };
                let counts = EquipmentCounts::try_from(input).expect("valid projection");
                assert_eq!(counts.axles.map(|n| u64::from(n.get())), axles);
                assert_eq!(counts.bogies.map(u64::from), bogies);
                assert_eq!(counts.traction_tyres.map(u64::from), traction_tyres);
            }
        }
    }
}

#[test]
fn refuse_an_invalid_member_before_accepting_the_group() -> io::Result<()> {
    let mut trace = String::new();
    let full = DecodedCounts {
        axles: Some(6),
        bogies: Some(2),
        traction_tyres: Some(4),
    };
    for n in (0..=256).chain([u64::MAX]) {
        let axles = EquipmentCounts::try_from(DecodedCounts {
            axles: Some(n),
            ..full
        });
        let bogies = EquipmentCounts::try_from(DecodedCounts {
            bogies: Some(n),
            ..full
        });
        let tyres = EquipmentCounts::try_from(DecodedCounts {
            traction_tyres: Some(n),
            ..full
        });
        for accepted in [axles.is_ok(), bogies.is_ok(), tyres.is_ok()] {
            trace.push(if accepted { 'A' } else { 'D' });
        }
        if (1..=255).contains(&n) {
            assert_eq!(
                axles.expect("axle count").axles.map(|v| u64::from(v.get())),
                Some(n)
            );
        } else {
            assert_eq!(axles, Err(CountError::Axles));
        }
        if n <= 255 {
            assert_eq!(bogies.expect("bogie count").bogies.map(u64::from), Some(n));
            assert_eq!(
                tyres.expect("tyre count").traction_tyres.map(u64::from),
                Some(n)
            );
        } else {
            assert_eq!(bogies, Err(CountError::Bogies));
            assert_eq!(tyres, Err(CountError::TractionTyres));
        }
    }
    writeln!(io::stdout().lock(), "equipment-counts-v1 {trace}")
}
