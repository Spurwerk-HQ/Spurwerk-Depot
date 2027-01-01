// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Offline turnout stock and authorised descriptive edits for T03 and T08.

#![cfg(test)]

use spwk_depot_equipment::api::{Length, Measurement, Source};
use spwk_depot_fitment::api::{Drive, Fitment, Part, ServoSupply, TurnoutStock};
use spwk_depot_inventory_policy::api::{
    AccountId, ArticleId, Authority, Binding, Decision, Description, DescriptionEdit, Field,
    FieldGrant, FieldPolicy, Generation, GrantId, InstallationId, InstanceId, Intent, InventoryId,
    RecordId, Revision,
};

const LINK: Binding = Binding {
    instance: InstanceId(1),
    inventory: InventoryId(2),
    account: AccountId(3),
    installation: InstallationId(4),
    grant: GrantId(5),
};
const ACCESS: Authority = Authority {
    binding: LINK,
    generation: Generation(6),
    member: Decision::Allow,
    installation: Decision::Allow,
};
const DRIVE: RecordId = RecordId(1);
const SERVO: RecordId = RecordId(2);
const ALTERNATIVE: RecordId = RecordId(3);
const SECOND: RecordId = RecordId(4);
const OUTPUT: RecordId = RecordId(5);
const MODEL: ArticleId = ArticleId(10);
const OTHER_MODEL: ArticleId = ArticleId(11);
const ORIGINAL: Description<'static> = Description {
    name: "Turnout drive",
    notes: Some("West yard"),
};
const RENAMED: Description<'static> = Description {
    name: "West turnout",
    ..ORIGINAL
};

fn drive() -> Drive<'static> {
    Drive {
        description: ORIGINAL,
        revision: Revision(1),
        travel: Measurement::Known {
            length: Length::from_micrometres(4_250).unwrap(),
            source: Source::Manufacturer,
        },
        compatible: &[MODEL, OTHER_MODEL],
        supply: ServoSupply::NoneIncluded,
    }
}

fn stock(first: Drive<'static>) -> TurnoutStock<'static> {
    let mut stock = TurnoutStock::new(LINK.instance, LINK.inventory, ACCESS.generation);
    assert_eq!(stock.register(DRIVE, Part::Drive(first)), Fitment::Applied);
    assert_eq!(
        stock.register(OUTPUT, Part::AccessoryOutput(ArticleId(12))),
        Fitment::Applied
    );
    stock
}

fn rename(revision: Revision) -> DescriptionEdit<'static> {
    DescriptionEdit {
        binding: LINK,
        generation: ACCESS.generation,
        record: DRIVE,
        revision,
        base: ORIGINAL,
        local: RENAMED,
    }
}

fn grants() -> [FieldGrant; 3] {
    [
        FieldGrant::new(Intent::Read(DRIVE), Field::Name),
        FieldGrant::new(Intent::Read(DRIVE), Field::Notes),
        FieldGrant::new(Intent::Edit(DRIVE), Field::Name),
    ]
}

#[test]
fn a_turnout_rename_preserves_the_fitted_servo_and_its_removal_restores_one_spare() {
    let mut stock = stock(drive());
    assert_eq!(stock.fitted(DRIVE), None);
    assert_eq!(stock.spares(MODEL), 0);
    assert_eq!(stock.fit(DRIVE, OUTPUT), Fitment::Refused);
    assert_eq!(stock.register(SERVO, Part::Servo(MODEL)), Fitment::Applied);
    assert_eq!(stock.spares(MODEL), 1);
    assert_eq!(stock.fit(DRIVE, SERVO), Fitment::Applied);
    let grants = grants();
    let policy = FieldPolicy::new(ACCESS, &grants, &grants);
    assert_eq!(
        stock.apply_description(&policy, rename(Revision(1))),
        Fitment::Refused
    );
    assert_eq!(
        stock.apply_description(&policy, rename(Revision(2))),
        Fitment::Applied
    );
    assert_eq!(stock.fitted(DRIVE), Some(SERVO));
    assert_eq!(stock.spares(MODEL), 0);
    let mut expected = Drive {
        description: RENAMED,
        revision: Revision(3),
        ..drive()
    };
    assert_eq!(stock.drive(DRIVE), Some(&expected));
    assert_eq!(stock.remove(DRIVE, SERVO), Fitment::Applied);
    assert_eq!(stock.remove(DRIVE, SERVO), Fitment::Refused);
    assert_eq!(stock.fitted(DRIVE), None);
    assert_eq!(stock.spares(MODEL), 1);
    expected.revision = Revision(4);
    assert_eq!(stock.drive(DRIVE), Some(&expected));
}

#[test]
fn original_contents_and_compatibility_never_allocate_stock() {
    let supplied = Drive {
        supply: ServoSupply::Included(MODEL),
        ..drive()
    };
    let mut stock = stock(supplied);
    assert_eq!(stock.spares(MODEL), 0);
    assert_eq!(stock.fitted(DRIVE), None);
    assert_eq!(
        stock.register(SECOND, Part::Drive(drive())),
        Fitment::Applied
    );
    assert_eq!(stock.register(SERVO, Part::Servo(MODEL)), Fitment::Applied);
    assert_eq!(
        stock.register(ALTERNATIVE, Part::Servo(OTHER_MODEL)),
        Fitment::Applied
    );
    let incompatible = RecordId(6);
    assert_eq!(
        stock.register(incompatible, Part::Servo(ArticleId(13))),
        Fitment::Applied
    );
    for (drive, servo) in [(DRIVE, DRIVE), (OUTPUT, SERVO), (DRIVE, incompatible)] {
        assert_eq!(stock.fit(drive, servo), Fitment::Refused);
    }
    assert_eq!(stock.fit(DRIVE, SERVO), Fitment::Applied);
    assert_eq!(
        stock.register(SERVO, Part::Drive(drive())),
        Fitment::Refused
    );
    for (drive, servo) in [(DRIVE, SERVO), (DRIVE, ALTERNATIVE), (SECOND, SERVO)] {
        assert_eq!(stock.fit(drive, servo), Fitment::Refused);
    }
    assert_eq!(stock.remove(SECOND, SERVO), Fitment::Refused);
    assert_eq!(stock.remove(DRIVE, ALTERNATIVE), Fitment::Refused);
    assert_eq!(stock.spares(MODEL), 0);
    assert_eq!(stock.spares(OTHER_MODEL), 1);
    assert_eq!(stock.remove(DRIVE, SERVO), Fitment::Applied);
    assert_eq!(stock.fit(SECOND, SERVO), Fitment::Applied);
    assert_eq!(stock.fit(DRIVE, ALTERNATIVE), Fitment::Applied);
    assert_eq!(stock.fitted(DRIVE), Some(ALTERNATIVE));
    assert_eq!(stock.fitted(SECOND), Some(SERVO));
    assert_eq!(stock.drive(DRIVE).unwrap().supply, supplied.supply);
    assert_eq!(stock.spares(OTHER_MODEL), 0);
}

#[test]
fn only_the_current_authorised_description_can_change() {
    let mut stock = stock(drive());
    let grants = grants();
    let edit = rename(Revision(1));
    for authority in [
        Authority {
            member: Decision::Deny,
            ..ACCESS
        },
        Authority {
            installation: Decision::Deny,
            ..ACCESS
        },
        Authority {
            generation: Generation(7),
            ..ACCESS
        },
        Authority {
            binding: Binding {
                inventory: InventoryId(9),
                ..LINK
            },
            ..ACCESS
        },
        Authority {
            binding: Binding {
                instance: InstanceId(9),
                ..LINK
            },
            ..ACCESS
        },
    ] {
        let policy = FieldPolicy::new(authority, &grants, &grants);
        let scoped = DescriptionEdit {
            binding: authority.binding,
            generation: authority.generation,
            ..edit
        };
        assert_eq!(stock.apply_description(&policy, scoped), Fitment::Refused);
    }
    let [name, notes, _] = grants;
    let read = [name, notes];
    let limited = FieldPolicy::new(ACCESS, &grants, &read);
    assert_eq!(stock.apply_description(&limited, edit), Fitment::Refused);
    let policy = FieldPolicy::new(ACCESS, &grants, &grants);
    for rejected in [
        DescriptionEdit {
            local: Description {
                notes: None,
                ..RENAMED
            },
            ..edit
        },
        DescriptionEdit {
            base: Description {
                name: "Wrong",
                ..ORIGINAL
            },
            ..edit
        },
        DescriptionEdit {
            local: Description {
                name: " ",
                ..ORIGINAL
            },
            ..edit
        },
        DescriptionEdit {
            binding: Binding {
                grant: GrantId(7),
                ..LINK
            },
            ..edit
        },
    ] {
        assert_eq!(stock.apply_description(&policy, rejected), Fitment::Refused);
    }
    assert_eq!(stock.drive(DRIVE), Some(&drive()));
}

#[test]
fn two_identical_servos_balance_after_every_sequence_of_four_changes() {
    const STEPS: u32 = 4;
    let drives = [DRIVE, SECOND];
    let servos = [SERVO, ALTERNATIVE];
    let actions = drives.len() * servos.len() * 2;
    for mut sequence in 0..actions.pow(STEPS) {
        let mut stock = stock(drive());
        assert_eq!(
            stock.register(SECOND, Part::Drive(drive())),
            Fitment::Applied
        );
        for id in servos {
            assert_eq!(stock.register(id, Part::Servo(MODEL)), Fitment::Applied);
        }
        let mut positions = [None, None];
        for _ in 0..STEPS {
            let action = sequence % actions;
            sequence /= actions;
            let position = action / (2 * servos.len());
            let host = drives[position];
            let unit = servos[(action / 2) % servos.len()];
            let (actual, expected) = if action.is_multiple_of(2) {
                let allowed = positions[position].is_none() && !positions.contains(&Some(unit));
                if allowed {
                    positions[position] = Some(unit);
                }
                (stock.fit(host, unit), allowed)
            } else {
                let allowed = positions[position] == Some(unit);
                if allowed {
                    positions[position] = None;
                }
                (stock.remove(host, unit), allowed)
            };
            assert_eq!(actual == Fitment::Applied, expected);
            assert_eq!(drives.map(|id| stock.fitted(id)), positions);
            assert_eq!(
                stock.spares(MODEL) + positions.iter().flatten().count(),
                servos.len()
            );
        }
    }
}

#[test]
fn revision_exhaustion_cannot_detach_or_edit_the_drive() {
    let mut stock = stock(Drive {
        revision: Revision(u32::MAX - 1),
        ..drive()
    });
    assert_eq!(stock.register(SERVO, Part::Servo(MODEL)), Fitment::Applied);
    assert_eq!(stock.fit(DRIVE, SERVO), Fitment::Applied);
    let grants = grants();
    let policy = FieldPolicy::new(ACCESS, &grants, &grants);
    assert_eq!(
        stock.apply_description(&policy, rename(Revision(u32::MAX))),
        Fitment::Refused
    );
    assert_eq!(stock.remove(DRIVE, SERVO), Fitment::Refused);
    assert_eq!(stock.fitted(DRIVE), Some(SERVO));
    assert_eq!(stock.drive(DRIVE).unwrap().description, ORIGINAL);
    assert_eq!(stock.spares(MODEL), 0);
}
