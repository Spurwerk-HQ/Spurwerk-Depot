// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T09 review of independent wagon descriptions after a stale revision.

#![cfg(test)]

mod common;

use common::{ACCESS, LINK};
use spwk_depot_inventory_policy::api::{
    Decision, Description, DescriptionEdit, DescriptionFields, DescriptionHead, DescriptionReview,
    Field, FieldGrant, FieldPolicy, Generation, Intent, RecordId, RecordKind, Revision,
};

const WAGON: RecordId = RecordId(3);
const BASE: Description<'static> = Description {
    name: "Coach",
    notes: Some("Interior lighting"),
};
const CURRENT: Revision = Revision(9);

fn grants() -> [FieldGrant; 4] {
    [
        FieldGrant::new(Intent::Read(WAGON), Field::Name),
        FieldGrant::new(Intent::Read(WAGON), Field::Notes),
        FieldGrant::new(Intent::Edit(WAGON), Field::Name),
        FieldGrant::new(Intent::Edit(WAGON), Field::Notes),
    ]
}

fn saved(local: Description<'static>) -> DescriptionEdit<'static> {
    DescriptionEdit {
        binding: LINK,
        generation: ACCESS.generation,
        record: WAGON,
        revision: Revision(8),
        base: BASE,
        local,
    }
}

fn current(values: Description<'static>) -> DescriptionHead<'static> {
    DescriptionHead::Present {
        revision: CURRENT,
        values,
    }
}

#[test]
fn an_independent_clear_preserves_the_phone_rename_without_asking_to_write_it() {
    let edit = saved(Description {
        notes: None,
        ..BASE
    });
    let remote = Description {
        name: "H0-003",
        ..BASE
    };
    let [read_name, read_notes, _, edit_notes] = grants();
    let rights = [read_name, read_notes, edit_notes];
    let decision = edit.review(
        RecordKind::Object,
        &FieldPolicy::new(ACCESS, &rights, &rights),
        |id| {
            assert_eq!(id, WAGON);
            current(remote)
        },
        |combined| {
            assert_eq!(
                combined,
                Description {
                    notes: None,
                    ..remote
                }
            );
            Decision::Allow
        },
    );
    assert_eq!(
        decision,
        DescriptionReview::Propose {
            revision: CURRENT,
            fields: DescriptionFields::Notes
        }
    );
}

#[test]
fn a_concurrent_note_change_blocks_the_entire_edit() {
    let edit = saved(Description {
        name: "H0-003",
        notes: None,
    });
    let remote = Description {
        notes: Some("Workshop"),
        ..BASE
    };
    let rights = grants();
    let policy = FieldPolicy::new(ACCESS, &rights, &rights);
    assert_eq!(
        edit.review(
            RecordKind::Object,
            &policy,
            |_| current(remote),
            |_| panic!("validated a partial edit")
        ),
        DescriptionReview::Competing(DescriptionFields::Notes)
    );
}

#[test]
fn current_permissions_cover_each_read_and_each_local_edit_before_lookup() {
    let edit = saved(Description {
        name: "H0-003",
        notes: None,
    });
    let rights = grants();
    for missing in 0..rights.len() {
        let mut partial = rights;
        partial.rotate_left(missing);
        let [_, partial @ ..] = &partial;
        for (member, device) in [
            (rights.as_slice(), partial.as_slice()),
            (partial.as_slice(), rights.as_slice()),
        ] {
            let policy = FieldPolicy::new(ACCESS, member, device);
            assert_eq!(
                edit.review(
                    RecordKind::Object,
                    &policy,
                    |_| panic!("read after withdrawal"),
                    |_| panic!("validated")
                ),
                DescriptionReview::Denied
            );
        }
    }
    let policy = FieldPolicy::new(ACCESS, &rights, &rights);
    for wrong in [
        DescriptionEdit {
            binding: common::other_grant(),
            ..edit
        },
        DescriptionEdit {
            generation: Generation(7),
            ..edit
        },
        DescriptionEdit {
            record: RecordId(4),
            ..edit
        },
    ] {
        assert_eq!(
            wrong.review(
                RecordKind::Object,
                &policy,
                |_| panic!("foreign lookup"),
                |_| panic!("validated")
            ),
            DescriptionReview::Denied
        );
    }
}

#[test]
fn withheld_archived_and_inconsistent_heads_cannot_supply_a_replacement() {
    let edit = saved(Description {
        notes: None,
        ..BASE
    });
    let rights = grants();
    let policy = FieldPolicy::new(ACCESS, &rights, &rights);
    for (head, expected) in [
        (DescriptionHead::Unavailable, DescriptionReview::Unavailable),
        (
            DescriptionHead::Archived,
            DescriptionReview::ArchiveConflict,
        ),
        (
            DescriptionHead::Present {
                revision: edit.revision,
                values: edit.local,
            },
            DescriptionReview::Unavailable,
        ),
    ] {
        assert_eq!(
            edit.review(
                RecordKind::Object,
                &policy,
                |_| head,
                |_| panic!("validated absent data")
            ),
            expected
        );
    }
}

#[test]
fn an_invalid_combination_requires_review_even_when_both_edits_are_valid_alone() {
    let edit = saved(Description {
        notes: None,
        ..BASE
    });
    let remote = Description {
        name: "H0-003",
        ..BASE
    };
    let rights = grants();
    let policy = FieldPolicy::new(ACCESS, &rights, &rights);
    let mut calls = 0;
    let result = edit.review(
        RecordKind::Object,
        &policy,
        |_| current(remote),
        |candidate| {
            calls += 1;
            assert_eq!(
                candidate,
                Description {
                    notes: None,
                    ..remote
                }
            );
            Decision::Deny
        },
    );
    assert_eq!(calls, 1);
    assert_eq!(result, DescriptionReview::InvalidCombination);
}

fn descriptions() -> impl Iterator<Item = Description<'static>> {
    ["Coach", "H0-003", "Dining car"]
        .into_iter()
        .flat_map(|name| {
            [None, Some("Lighting"), Some("Workshop")]
                .into_iter()
                .map(move |notes| Description { name, notes })
        })
}

fn agreed<T: Eq + Copy>(base: T, local: T, remote: T) -> Option<T> {
    if local == remote || base == local {
        Some(remote)
    } else if base == remote {
        Some(local)
    } else {
        None
    }
}

fn compare(
    policy: &FieldPolicy<'_>,
    edit: DescriptionEdit<'static>,
    remote: Description<'static>,
    validation: Decision,
) -> DescriptionReview {
    let name = agreed(edit.base.name, edit.local.name, remote.name);
    let notes = agreed(edit.base.notes, edit.local.notes, remote.notes);
    let combined = name
        .zip(notes)
        .map(|(name, notes)| Description { name, notes });
    let mut checked = false;
    let actual = edit.review(
        RecordKind::Object,
        policy,
        |_| current(remote),
        |value| {
            assert_eq!(Some(value), combined);
            assert!(!checked, "validate each proposal once");
            checked = true;
            validation
        },
    );
    let propose = |fields| match validation {
        Decision::Allow => DescriptionReview::Propose {
            revision: CURRENT,
            fields,
        },
        Decision::Deny => DescriptionReview::InvalidCombination,
    };
    let expected = match (name, notes) {
        (None, None) => DescriptionReview::Competing(DescriptionFields::Both),
        (None, Some(_)) => DescriptionReview::Competing(DescriptionFields::Name),
        (Some(_), None) => DescriptionReview::Competing(DescriptionFields::Notes),
        (Some(name), Some(notes)) => match (name == remote.name, notes == remote.notes) {
            (true, true) => DescriptionReview::Unchanged,
            (true, false) => propose(DescriptionFields::Notes),
            (false, true) => propose(DescriptionFields::Name),
            (false, false) => propose(DescriptionFields::Both),
        },
    };
    assert_eq!(actual, expected);
    assert_eq!(
        checked,
        matches!(
            expected,
            DescriptionReview::Propose { .. } | DescriptionReview::InvalidCombination
        )
    );
    actual
}

fn marker(review: DescriptionReview) -> u8 {
    let field = |fields| match fields {
        DescriptionFields::Name => b'N',
        DescriptionFields::Notes => b'T',
        DescriptionFields::Both => b'B',
        _ => panic!("unexpected descriptive field"),
    };
    match review {
        DescriptionReview::Unchanged => b'-',
        DescriptionReview::InvalidCombination => b'!',
        DescriptionReview::Propose { fields, .. } => field(fields),
        DescriptionReview::Competing(fields) => field(fields).to_ascii_lowercase(),
        DescriptionReview::Denied
        | DescriptionReview::Unavailable
        | DescriptionReview::ArchiveConflict => {
            panic!("expected a complete authorised description")
        }
        _ => panic!("unknown review result"),
    }
}

#[test]
fn all_name_and_note_triples_preserve_remote_only_values_and_reject_partial_merges()
-> std::io::Result<()> {
    use std::io::Write as _;

    let mut trace = Vec::new();
    let rights = grants();
    let policy = FieldPolicy::new(ACCESS, &rights, &rights);
    for base in descriptions() {
        for local in descriptions() {
            for remote in descriptions() {
                let edit = DescriptionEdit {
                    base,
                    ..saved(local)
                };
                for validation in [Decision::Allow, Decision::Deny] {
                    trace.push(marker(compare(&policy, edit, remote, validation)));
                }
            }
        }
    }
    let mut output = std::io::stdout().lock();
    output.write_all(b"description-v1 ")?;
    output.write_all(&trace)?;
    writeln!(output)
}

#[test]
fn generic_edits_cannot_read_or_change_a_location_or_definition() {
    let edit = saved(Description {
        notes: None,
        ..BASE
    });
    let rights = grants();
    let policy = FieldPolicy::new(ACCESS, &rights, &rights);
    for kind in [RecordKind::Location, RecordKind::Definition] {
        let result = edit.review(
            kind,
            &policy,
            |_| panic!("unexpected description lookup on {kind:?}"),
            |_| panic!("unexpected validation"),
        );
        assert_eq!(result, DescriptionReview::Denied);
    }
}

#[test]
fn the_workshop_move_alone_does_not_invalidate_an_independent_note() {
    let edit = saved(Description {
        notes: Some("New lighting"),
        ..BASE
    });
    let rights = grants();
    let policy = FieldPolicy::new(ACCESS, &rights, &rights);
    for revision in [edit.revision, CURRENT] {
        assert_eq!(
            edit.review(
                RecordKind::Object,
                &policy,
                |_| DescriptionHead::Present {
                    revision,
                    values: BASE
                },
                |candidate| {
                    assert_eq!(candidate, edit.local);
                    Decision::Allow
                }
            ),
            DescriptionReview::Propose {
                revision,
                fields: DescriptionFields::Notes
            }
        );
    }
    assert!(!format!("{edit:?}").contains("New lighting"));
}
