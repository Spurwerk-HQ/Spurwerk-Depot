// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T09 lost edit reply and read-only warranty after a synthetic restore.

use std::io::{self, Write as _};

use spwk_depot_inventory_policy::api::{
    self, Authority, Decision, Disclosure, Field, FieldGrant, FieldPolicy, GrantId, Intent,
    Mutation, OutcomeRefusal, Replay, Revision, Write,
};

use super::{ACCESS, COMMIT, LINK, ORIGINAL, RESTORED};

const FRESH: Authority = Authority {
    binding: api::Binding {
        grant: GrantId(16),
        ..LINK
    },
    generation: RESTORED,
    ..ACCESS
};

fn lost_reply(current: Authority, trace: &mut String) -> io::Result<()> {
    let edit = Mutation {
        key: ORIGINAL,
        write: Write::Edit(COMMIT.record.id, Revision(2)),
        body: b"first edit",
    };
    trace.push(
        match api::replay(current, edit, |_| panic!("old replay lookup")) {
            Replay::Denied => 'D',
            Replay::Reconcile => 'R',
            Replay::Confirmed(_) | Replay::KeyReuse => {
                return Err(io::Error::other("unexpected old edit result"));
            }
            _ => return Err(io::Error::other("unknown replay decision")),
        },
    );
    let before = api::outcome(ORIGINAL, |_| current, |_| panic!("old receipt lookup"));
    let during = api::outcome(
        ORIGINAL,
        |target| if target.is_none() { ACCESS } else { current },
        |key| {
            assert_eq!(key, ORIGINAL);
            Some(COMMIT)
        },
    );
    for decision in [before, during] {
        trace.push(match decision {
            Err(OutcomeRefusal::Denied) => 'D',
            Err(OutcomeRefusal::Reconcile) => 'R',
            _ => return Err(io::Error::other("old receipt confirmed after restore")),
        });
    }
    Ok(())
}

fn end_visible(member: &[FieldGrant], installation: &[FieldGrant]) -> bool {
    let policy = FieldPolicy::new(FRESH, member, installation);
    for (binding, generation) in [(LINK, RESTORED), (FRESH.binding, ACCESS.generation)] {
        let stale = policy.read_warranty(binding, generation, COMMIT.record, |_| {
            panic!("unexpected stale provider lookup")
        });
        assert!(matches!(stale, Disclosure::Withheld));
    }
    let offer = policy.read_warranty(FRESH.binding, RESTORED, COMMIT.record, |id| {
        assert_eq!(id, COMMIT.record.id);
        Some("Sample")
    });
    matches!(offer, Disclosure::Visible(value) if value.end == Decision::Allow)
}

#[test]
fn restored_warranty() -> io::Result<()> {
    let mut trace = String::new();
    lost_reply(
        Authority {
            generation: RESTORED,
            ..ACCESS
        },
        &mut trace,
    )?;
    lost_reply(FRESH, &mut trace)?;
    assert_eq!(trace, "RRRDDD");

    let grant = |field| FieldGrant::new(Intent::Read(COMMIT.record.id), field);
    let provider = grant(Field::WarrantyProvider);
    let end = grant(Field::WarrantyEnd);
    let both = [provider, end];
    let sets: [&[FieldGrant]; 4] = [&[], &[provider], &[end], &both];
    for member in sets {
        for installation in sets {
            let visible = end_visible(member, installation);
            assert_eq!(visible, member == both && installation == both);
            for date in [None, Some("2028-01-01"), Some("2029-01-01")] {
                trace.push_str(date.filter(|_| visible).unwrap_or("----------"));
            }
        }
    }
    writeln!(io::stdout().lock(), "restored-warranty-v1 {trace}")
}
