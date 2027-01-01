// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Life cycle of choices in one authorised inventory snapshot.

#![cfg(test)]

use spwk_depot_inventory_policy::api::{
    ChoiceError, ChoiceField, ChoiceId, ChoiceKey, ChoiceList, ChoiceMode, ChoiceState, Generation,
    InstanceId, InventoryId, RecordId,
};

const SURFACE: ChoiceField = ChoiceField {
    instance: InstanceId(1),
    inventory: InventoryId(3),
    generation: Generation(2),
    definition: RecordId(12),
};
const BRASS: ChoiceKey = ChoiceKey {
    field: SURFACE,
    id: ChoiceId(3),
};

#[test]
fn a_rename_preserves_the_saved_key() {
    let mut list = ChoiceList::new(SURFACE, ChoiceMode::Single);
    list.add(BRASS.id, "Brass").unwrap();
    list.check_new(&[BRASS]).unwrap();
    list.rename(BRASS, "Polished brass").unwrap();
    let value = list.resolve(BRASS).expect("recorded surface");
    assert_eq!(value.label, "Polished brass");
    assert_eq!(value.state, ChoiceState::Active);
}

#[test]
fn archived_options_remain_visible_but_cannot_be_proposed_or_selected() {
    let mut list = ChoiceList::new(SURFACE, ChoiceMode::Single);
    list.add(BRASS.id, "Brass").unwrap();
    let proposal = [BRASS];
    list.check_new(&proposal).unwrap();
    list.archive(BRASS).unwrap();

    let value = list.resolve(BRASS).expect("recorded option");
    assert_eq!(value.state, ChoiceState::Archived);
    assert_eq!(value.label, "Brass");
    assert_eq!(list.check_new(&proposal), Err(ChoiceError::Unavailable));
    assert_eq!(list.add(BRASS.id, "Wood"), Err(ChoiceError::DuplicateId));
    list.rename(BRASS, "Brass finish").unwrap();
    assert_eq!(list.check_new(&[BRASS]), Err(ChoiceError::Unavailable));
    assert_eq!(list.resolve(BRASS).unwrap().state, ChoiceState::Archived);
}

const WOOD: ChoiceKey = ChoiceKey {
    field: SURFACE,
    id: ChoiceId(8),
};

#[test]
fn multiple_selections_require_distinct_active_options() {
    let mut list = ChoiceList::new(SURFACE, ChoiceMode::Multiple);
    list.add(BRASS.id, "Brass").unwrap();
    list.add(WOOD.id, "Wood").unwrap();
    list.check_new(&[WOOD, BRASS]).unwrap();
    list.check_new(&[WOOD]).unwrap();
    assert_eq!(list.check_new(&[]), Err(ChoiceError::Cardinality));
    assert_eq!(
        list.check_new(&[BRASS, WOOD, BRASS]),
        Err(ChoiceError::DuplicateId)
    );
    list.archive(BRASS).unwrap();
    assert_eq!(
        list.check_new(&[WOOD, BRASS]),
        Err(ChoiceError::Unavailable)
    );
    list.check_new(&[WOOD]).unwrap();
}

#[test]
fn the_same_option_number_from_another_field_or_snapshot_is_unavailable() {
    let mut list = ChoiceList::new(SURFACE, ChoiceMode::Single);
    list.add(BRASS.id, "Brass").unwrap();
    for field in [
        ChoiceField {
            inventory: InventoryId(8),
            ..SURFACE
        },
        ChoiceField {
            instance: InstanceId(5),
            ..SURFACE
        },
        ChoiceField {
            generation: Generation(1),
            ..SURFACE
        },
        ChoiceField {
            definition: RecordId(23),
            ..SURFACE
        },
    ] {
        let other = ChoiceKey { field, ..BRASS };
        assert_eq!(list.check_new(&[other]), Err(ChoiceError::Unavailable));
        assert!(list.resolve(other).is_none());
        assert_eq!(list.archive(other), Err(ChoiceError::Unavailable));
        assert_eq!(list.rename(other, "Oak"), Err(ChoiceError::Unavailable));
    }
    assert_eq!(list.check_new(&[]), Err(ChoiceError::Cardinality));
    assert_eq!(list.check_new(&[WOOD]), Err(ChoiceError::Unavailable));
    list.add(WOOD.id, "Wood").unwrap();
    assert_eq!(
        list.check_new(&[WOOD, BRASS]),
        Err(ChoiceError::Cardinality)
    );
}

#[test]
fn failed_changes_keep_the_original_label_and_state() {
    let mut list = ChoiceList::new(SURFACE, ChoiceMode::Single);
    list.add(BRASS.id, "Brass").unwrap();
    for invalid in ["", "  ", "\u{2003}", "Brass\n"] {
        assert_eq!(list.add(WOOD.id, invalid), Err(ChoiceError::InvalidLabel));
        assert_eq!(list.rename(BRASS, invalid), Err(ChoiceError::InvalidLabel));
    }
    assert_eq!(list.archive(WOOD), Err(ChoiceError::Unavailable));
    assert_eq!(list.rename(WOOD, "Oak"), Err(ChoiceError::Unavailable));
    assert_eq!(list.add(BRASS.id, "Oak"), Err(ChoiceError::DuplicateId));
    assert_eq!(list.resolve(BRASS).unwrap().label, "Brass");
    list.check_new(&[BRASS]).unwrap();
}

#[test]
fn same_number_in_another_inventory_is_unavailable_in_either_order() {
    let mut list = ChoiceList::new(SURFACE, ChoiceMode::Multiple);
    list.add(BRASS.id, "Brass").unwrap();
    let other = ChoiceKey {
        field: ChoiceField {
            inventory: InventoryId(8),
            ..SURFACE
        },
        ..BRASS
    };
    for keys in [[BRASS, other], [other, BRASS]] {
        assert_eq!(list.check_new(&keys), Err(ChoiceError::Unavailable));
    }
}

#[test]
fn diagnostic_output_omits_active_and_archived_labels() {
    let mut list = ChoiceList::new(SURFACE, ChoiceMode::Multiple);
    list.add(BRASS.id, "Private finish").unwrap();
    list.add(WOOD.id, "Former finish").unwrap();
    list.archive(WOOD).unwrap();
    for output in [
        format!("{list:?}"),
        format!("{:?}", list.resolve(BRASS)),
        format!("{:#?}", list.resolve(WOOD)),
    ] {
        assert!(!output.contains("Private finish"));
        assert!(!output.contains("Former finish"));
    }
}
