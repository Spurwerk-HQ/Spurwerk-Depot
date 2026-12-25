// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T08 readback of an exact record after selecting one of two matching vehicles or a lot.

#![cfg(test)]

mod common;

use std::io::{self, Write as _};

use spwk_depot_inventory_policy::api::{
    AccountId, Authority, Binding, Decision, Disclosure, Field, FieldGrant, FieldPolicy,
    Generation, InstallationId, InstanceId, Intent, InventoryId, RecordId, RecordKind, RecordRead,
    RecordRef,
};

use crate::common::{ACCESS, LINK};

const FIRST: RecordRef = RecordRef {
    kind: RecordKind::Object,
    id: RecordId(17),
};
const SECOND: RecordRef = RecordRef {
    id: RecordId(18),
    ..FIRST
};
const LOT: RecordRef = RecordRef {
    kind: RecordKind::Lot,
    id: RecordId(19),
};

fn candidates(selected: RecordRef, sibling: RecordRef) -> [(Authority, RecordRef); 9] {
    let foreign = |binding| (Authority { binding, ..ACCESS }, selected);
    let kind = if selected == LOT {
        RecordKind::Object
    } else {
        RecordKind::Lot
    };
    [
        (ACCESS, selected),
        foreign(Binding {
            instance: InstanceId(8),
            ..LINK
        }),
        foreign(Binding {
            inventory: InventoryId(8),
            ..LINK
        }),
        foreign(Binding {
            account: AccountId(8),
            ..LINK
        }),
        foreign(Binding {
            installation: InstallationId(8),
            ..LINK
        }),
        foreign(common::other_grant()),
        (
            Authority {
                generation: Generation(8),
                ..ACCESS
            },
            selected,
        ),
        (ACCESS, RecordRef { kind, ..selected }),
        (ACCESS, sibling),
    ]
}

#[test]
fn selected_records() -> io::Result<()> {
    let mut trace = String::new();
    let another_lot = RecordRef {
        id: RecordId(20),
        ..LOT
    };
    for (selected, sibling) in [(FIRST, SECOND), (SECOND, FIRST), (LOT, another_lot)] {
        let request = RecordRead {
            binding: LINK,
            generation: ACCESS.generation,
            record: selected,
        };
        for (access, resolved) in candidates(selected, sibling) {
            let grants = [FieldGrant::new(Intent::Read(resolved.id), Field::Name)];
            let options = [&[][..], grants.as_slice()];
            for member in options {
                for installation in options {
                    let policy = FieldPolicy::new(access, member, installation);
                    let mut called = false;
                    let result = request.read(&policy, resolved, Field::Name, |record, field| {
                        called = true;
                        assert_eq!((record, field), (selected, Field::Name));
                        record
                    });
                    let allowed = access.binding == LINK
                        && access.generation == ACCESS.generation
                        && resolved == selected
                        && !member.is_empty()
                        && !installation.is_empty();
                    assert_eq!(called, allowed, "{resolved:?} at {}", trace.len());
                    if allowed {
                        assert!(
                            matches!(result, Disclosure::Visible(record) if record == selected)
                        );
                    } else {
                        assert!(matches!(result, Disclosure::Withheld));
                    }
                    trace.push(if called { 'A' } else { '-' });
                }
            }
        }
    }
    assert_eq!(trace.len(), 108);
    writeln!(io::stdout().lock(), "selected-records-v1 {trace}")
}

const ARTICLE: RecordRef = RecordRef {
    kind: RecordKind::Article,
    id: RecordId(21),
};

fn policies(authority: Authority, grants: &[FieldGrant; 2]) -> [FieldPolicy<'_>; 4] {
    let [other, requested] = grants.each_ref().map(std::slice::from_ref);
    [
        FieldPolicy::new(authority, other, other),
        FieldPolicy::new(authority, other, requested),
        FieldPolicy::new(authority, requested, other),
        FieldPolicy::new(authority, requested, requested),
    ]
}

fn article_decision(
    holding: RecordRead,
    reference: Option<RecordId>,
    source: &FieldPolicy<'_>,
    resolved: RecordRef,
    target: &FieldPolicy<'_>,
) -> char {
    let link = holding.read(
        source,
        holding.record,
        Field::ArticleReference,
        |record, field| {
            assert_eq!((record, field), (holding.record, Field::ArticleReference));
            reference
        },
    );
    let id = match link {
        Disclosure::Withheld => return '-',
        Disclosure::Visible(value) => value,
        _ => panic!("unexpected reference disclosure"),
    };
    let Some(id) = id else {
        return 'C';
    };
    let article = RecordRead {
        record: RecordRef {
            kind: RecordKind::Article,
            id,
        },
        ..holding
    };
    let name = article.read(target, resolved, Field::Name, |record, field| {
        assert_eq!((record, field), (ARTICLE, Field::Name));
    });
    match name {
        Disclosure::Withheld => 'R',
        Disclosure::Visible(()) => 'A',
        _ => panic!("unexpected article disclosure"),
    }
}

#[test]
fn article_readback() -> io::Result<()> {
    let mut trace = String::new();
    let sibling = RecordRef {
        id: RecordId(22),
        ..ARTICLE
    };
    for record in [FIRST, LOT] {
        let holding = RecordRead {
            binding: LINK,
            generation: ACCESS.generation,
            record,
        };
        let source = [Field::Name, Field::ArticleReference]
            .map(|field| FieldGrant::new(Intent::Read(record.id), field));
        for reference in [Some(ARTICLE.id), None] {
            for (authority, resolved) in candidates(ARTICLE, sibling) {
                let target = [Field::Manufacturer, Field::Name]
                    .map(|field| FieldGrant::new(Intent::Read(resolved.id), field));
                for from in policies(ACCESS, &source) {
                    for to in policies(authority, &target) {
                        trace.push(article_decision(holding, reference, &from, resolved, &to));
                    }
                }
            }
        }
    }
    let linked = format!("------------RRRA{}", "------------RRRR".repeat(8));
    let cleared = "------------CCCC".repeat(9);
    assert_eq!(trace, format!("{linked}{cleared}").repeat(2));
    writeln!(io::stdout().lock(), "article-readback-v1 {trace}")
}

#[test]
fn a_name_preview_cannot_read_the_price_or_edit_the_record() {
    let request = RecordRead {
        binding: LINK,
        generation: ACCESS.generation,
        record: FIRST,
    };
    let grants = [FieldGrant::new(Intent::Read(FIRST.id), Field::Name)];
    let policy = FieldPolicy::new(ACCESS, &grants, &grants);
    let mut called = false;
    let price = request.read(&policy, FIRST, Field::Price, |_, _| called = true);
    assert!(matches!(price, Disclosure::Withheld));
    assert!(!called);
    assert_eq!(
        policy.check(
            LINK,
            ACCESS.generation,
            Intent::Edit(FIRST.id),
            &[Field::Name]
        ),
        Decision::Deny
    );
}
