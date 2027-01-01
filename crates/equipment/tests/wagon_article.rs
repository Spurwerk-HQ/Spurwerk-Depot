// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! INV-01 and INV-02 trial for an unidentified wagon.

#![cfg(test)]

use spwk_depot_equipment::api::{
    Compartment, Length, Margin, Measurement, Pantograph, Source, StorageFit, VehicleEquipment,
    WagonArticle, WagonCategory,
};

#[test]
fn an_unidentified_wagon_needs_only_a_name_and_category() {
    for category in [WagonCategory::Coach, WagonCategory::Freight] {
        let name = "007 / Kühlwagen A & B";
        let article = WagonArticle::new(name, category).expect("named article");
        assert_eq!(article.designation(), name);
        assert_eq!(article.category(), category);
        let dimensions = article.dimensions();
        assert_eq!(dimensions.over_buffers, Measurement::Unknown);
        assert_eq!(dimensions.over_couplings, Measurement::Unknown);
        assert_eq!(dimensions.maximum_width, Measurement::Unknown);
        assert_eq!(dimensions.running_height, Measurement::Unknown);
        assert_eq!(dimensions.pantograph, Pantograph::Unknown);
    }
}

#[test]
fn a_missing_designation_does_not_create_an_article() {
    for name in ["", "  ", "\u{a0}", "A\nB", "A\0B"] {
        assert!(WagonArticle::new(name, WagonCategory::Freight).is_none());
    }
}

#[test]
fn an_individual_measurement_leaves_the_other_wagon_unmeasured() {
    let article = WagonArticle::new("007-B", WagonCategory::Freight).expect("named article");
    let known = |mm| Measurement::Known {
        length: Length::from_millimetres(mm).expect("positive millimetres"),
        source: Source::Measured,
    };
    let individual = VehicleEquipment {
        coupling_override: Some(known(124)),
        ..VehicleEquipment::default()
    };
    let assess = |equipment: VehicleEquipment| {
        Compartment::Vacant.assess(
            known(120),
            equipment.over_couplings(article.dimensions()),
            Margin::None,
        )
    };
    assert!(matches!(assess(individual), StorageFit::Overlength { .. }));
    assert_eq!(assess(VehicleEquipment::default()), StorageFit::Unknown);
}
