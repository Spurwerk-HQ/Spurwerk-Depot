// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! INV-02 identity, inventory number changes and T01 duplicates.

#![cfg(test)]

use spwk_depot_inventory_policy::api::{
    ArticleId, Generation, InstanceId, InventoryId, InventoryNumber, NumberError, ObjectKey,
    ObjectNumbers, RecordId,
};

const COACH: ArticleId = ArticleId(85);

fn key(id: u32) -> ObjectKey {
    ObjectKey {
        instance: InstanceId(12),
        inventory: InventoryId(23),
        generation: Generation(34),
        object: RecordId(id),
    }
}

fn number(text: &str) -> InventoryNumber<'_> {
    InventoryNumber::new(text).expect("sample number")
}

fn register() -> ObjectNumbers<'static> {
    ObjectNumbers::new(InstanceId(12), InventoryId(23), Generation(34))
}

#[test]
fn the_number_changes_but_the_two_coaches_keep_their_identities() {
    let mut objects = register();
    let first = key(1);
    let second = key(2);
    objects.register(first, COACH, number("0007")).unwrap();
    objects.register(second, COACH, number("7")).unwrap();
    assert_eq!(objects.find(number("0007")), Some(first));
    assert_eq!(objects.find(number("7")), Some(second));

    objects.renumber(first, number("H0-007")).unwrap();
    assert_eq!(objects.find(number("0007")), None);
    assert_eq!(objects.find(number("H0-007")), Some(first));
    assert_eq!(objects.find(number("7")), Some(second));
    assert_eq!(objects.article(first), Some(COACH));
    assert_eq!(objects.article(second), Some(COACH));
    assert_eq!(objects.number(first).unwrap().text(), "H0-007");
}

#[test]
fn duplicate_ids_and_occupied_numbers_do_not_replace_a_record() {
    let mut objects = register();
    let first = key(1);
    let second = key(2);
    let a = number("W-01");
    let b = number("W-02");
    objects.register(first, COACH, a).unwrap();
    assert_eq!(
        objects.register(first, ArticleId(3), b),
        Err(NumberError::DuplicateId)
    );
    assert_eq!(
        objects.register(second, COACH, a),
        Err(NumberError::Occupied)
    );
    assert_eq!(objects.renumber(second, b), Err(NumberError::Unavailable));
    objects.register(second, COACH, b).unwrap();
    assert_eq!(objects.renumber(first, b), Err(NumberError::Occupied));
    objects.renumber(first, a).unwrap();
    assert_eq!(objects.find(a), Some(first));
    assert_eq!(objects.find(b), Some(second));
    assert_eq!(objects.number(first), Some(a));
    assert_eq!(objects.number(second), Some(b));
    assert_eq!(objects.article(first), Some(COACH));
}

#[test]
fn matching_numbers_in_another_inventory_or_restore_are_independent() {
    let mut objects = register();
    let original = key(17);
    let label = number("W-0042");
    objects.register(original, COACH, label).unwrap();
    for other in [
        ObjectKey {
            instance: InstanceId(13),
            ..original
        },
        ObjectKey {
            inventory: InventoryId(24),
            ..original
        },
        ObjectKey {
            generation: Generation(35),
            ..original
        },
    ] {
        let mut separate = ObjectNumbers::new(other.instance, other.inventory, other.generation);
        separate.register(other, ArticleId(9), label).unwrap();
        assert_eq!(separate.find(label), Some(other));
        assert_eq!(
            objects.register(other, COACH, label),
            Err(NumberError::Unavailable)
        );
        assert_eq!(
            objects.renumber(other, number("X")),
            Err(NumberError::Unavailable)
        );
        assert_eq!(objects.number(other), None);
        assert_eq!(objects.article(other), None);
        assert_eq!(objects.find(label), Some(original));
    }
}

#[test]
fn preserve_exact_visible_text_and_refuse_empty_or_control_values() {
    for invalid in [
        "",
        "  ",
        "\u{2003}",
        "W\n01",
        "W\0",
        "\t7",
        " 007",
        "007 ",
        "\u{a0}W",
        "W\u{2003}",
    ] {
        assert_eq!(InventoryNumber::new(invalid), None);
    }
    let mut objects = register();
    for (id, text) in [(1, "W-0001"), (2, "Ä 03"), (3, "w-0001")] {
        objects.register(key(id), COACH, number(text)).unwrap();
        assert_eq!(objects.find(number(text)), Some(key(id)));
        assert_eq!(number(text).text(), text);
    }
}
