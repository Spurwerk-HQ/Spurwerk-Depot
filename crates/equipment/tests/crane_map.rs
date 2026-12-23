// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T03 control descriptions for a synthetic single-hook crane.

use spwk_depot_equipment::api::{CraneBinding, CraneControl, CraneFunction, CraneMap, CraneMode};

const RAISE_KEY: CraneControl = CraneControl::Key(5);
const LOWER_KEY: CraneControl = CraneControl::Key(6);

fn binding(mode: CraneMode, control: CraneControl, function: CraneFunction) -> CraneBinding {
    CraneBinding {
        mode,
        control,
        function,
    }
}

fn factory() -> [CraneBinding; 4] {
    [
        binding(CraneMode::Travel, CraneControl::Dial, CraneFunction::Drive),
        binding(CraneMode::Working, CraneControl::Dial, CraneFunction::Slew),
        binding(CraneMode::Working, RAISE_KEY, CraneFunction::Raise),
        binding(CraneMode::Working, LOWER_KEY, CraneFunction::Lower),
    ]
}

#[test]
fn the_same_dial_has_two_roles_and_keys_do_not_leak_between_modes() {
    let article = CraneMap::new(factory()).expect("unique factory mappings");
    let vehicle = CraneMap::default();
    let lookup = |mode, control| vehicle.resolve(&article, mode, control);
    assert_eq!(
        lookup(CraneMode::Travel, CraneControl::Dial),
        CraneFunction::Drive
    );
    assert_eq!(
        lookup(CraneMode::Working, CraneControl::Dial),
        CraneFunction::Slew
    );
    assert_eq!(lookup(CraneMode::Travel, RAISE_KEY), CraneFunction::Unknown);
    let raise = lookup(CraneMode::Working, RAISE_KEY);
    let lower = lookup(CraneMode::Working, LOWER_KEY);
    assert_eq!(raise, CraneFunction::Raise);
    assert_eq!(lower, CraneFunction::Lower);
    assert!(raise.excludes(lower));
    assert!(lower.excludes(raise));
    assert!(!raise.excludes(CraneFunction::Slew));
}

#[test]
fn an_individual_remap_masks_only_the_recorded_entries() {
    let article = CraneMap::new(factory()).expect("unique factory mappings");
    let vehicle = CraneMap::new([
        binding(CraneMode::Working, RAISE_KEY, CraneFunction::Unassigned),
        binding(CraneMode::Working, LOWER_KEY, CraneFunction::Unknown),
        binding(CraneMode::Travel, RAISE_KEY, CraneFunction::Raise),
    ])
    .expect("unique overrides");
    assert_eq!(
        vehicle.resolve(&article, CraneMode::Working, RAISE_KEY),
        CraneFunction::Unassigned
    );
    assert_eq!(
        vehicle.resolve(&article, CraneMode::Working, LOWER_KEY),
        CraneFunction::Unknown
    );
    assert_eq!(
        vehicle.resolve(&article, CraneMode::Travel, RAISE_KEY),
        CraneFunction::Raise
    );
    assert_eq!(
        vehicle.resolve(&article, CraneMode::Working, CraneControl::Dial),
        CraneFunction::Slew
    );
    let sibling = CraneMap::default();
    assert_eq!(
        sibling.resolve(&article, CraneMode::Working, RAISE_KEY),
        CraneFunction::Raise
    );
}

#[test]
fn duplicate_controls_in_one_mode_cannot_silently_overwrite_a_mapping() {
    let entry = binding(CraneMode::Working, RAISE_KEY, CraneFunction::Raise);
    assert!(CraneMap::new([entry, entry]).is_none());
    assert!(
        CraneMap::new([
            entry,
            binding(CraneMode::Working, RAISE_KEY, CraneFunction::Lower)
        ])
        .is_none()
    );
}
