// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Replay a delivered upload creation whose response was lost.

use core::time::Duration;

use spwk_depot_media_study::api::{
    AttachmentId, Bytes, FileGrants, FileTransfer, InventoryId, PieceEnd, RepresentationDigest,
    UploadAccess, UploadAction, UploadDecision, UploadDeclaration, UploadId, UploadKey,
    UploadMaxAge, UploadMedia, UploadOperation, UploadOwner, UploadPost, UploadReplay,
    UploadSubmission,
};

use super::replay_fixture as fixture;
use super::replay_fixture::{COMPLETE, RESOURCE};
use super::{DOCUMENT, INSPECTED};

#[test]
fn creation_lifetime_is_measured_after_lookup() -> std::io::Result<()> {
    use std::fmt::Write as _;
    use std::io::{self, Write as _};

    let request = UploadPost {
        end: PieceEnd::More,
        ..fixture::post()
    };
    let (_, mut entry) = fixture::first(request);
    let deadline = Duration::from_hours(24);
    let mut trace = String::new();
    let mut before = super::access();
    for (age, seconds) in [
        (Duration::ZERO, 86_400),
        (Duration::from_nanos(1), 86_399),
        (Duration::from_hours(1), 82_800),
        (deadline.checked_sub(Duration::from_secs(1)).unwrap(), 1),
        (deadline.checked_sub(Duration::from_nanos(1)).unwrap(), 0),
    ] {
        let after = UploadAccess {
            age,
            ..super::access()
        };
        let mut observations = [before, after].into_iter();
        before = after;
        let reply = request.replay(|| observations.next().unwrap(), |_| Some(&entry));
        let UploadReplay::Pending(id, limit) = reply else {
            panic!("expected the original upload")
        };
        assert_eq!(id, RESOURCE);
        assert_eq!(limit.seconds(), seconds);
        let position = entry.apply(after, UploadAction::Offset, |_| panic!("read"));
        assert_eq!(
            position,
            UploadDecision::Pending(super::size(COMPLETE.len()))
        );
        assert_eq!(UploadMaxAge::remaining(age), Some(limit));
        write!(trace, "{},", limit.seconds()).unwrap();
    }
    let at = UploadAccess {
        age: deadline,
        ..super::access()
    };
    let mut crossing = [before, at].into_iter();
    assert_eq!(
        request.replay(|| crossing.next().unwrap(), |_| Some(&entry)),
        UploadReplay::Expired
    );
    assert_eq!(
        request.replay(|| at, |_| Some(&entry)),
        UploadReplay::Expired
    );
    assert_eq!(UploadMaxAge::remaining(deadline), None);
    assert_eq!(UploadMaxAge::remaining(Duration::MAX), None);
    writeln!(io::stdout().lock(), "upload-lifetime-v1 {trace}expired")
}

#[test]
fn repeating_the_first_request_preserves_every_advanced_prefix() {
    for initial in 0..=COMPLETE.len() {
        let request = UploadPost {
            bytes: &COMPLETE[..initial],
            end: PieceEnd::More,
            ..fixture::post()
        };
        for offset in initial..=COMPLETE.len() {
            let (decision, mut entry) = fixture::first(request);
            assert_eq!(decision, UploadDecision::Pending(super::size(initial)));
            assert_eq!(
                fixture::retry(request, &entry),
                UploadReplay::Pending(RESOURCE, UploadMaxAge::INITIAL)
            );
            let suffix = super::piece(initial, &COMPLETE[initial..offset], PieceEnd::More);
            assert_eq!(
                entry.apply(super::access(), suffix, |_| panic!("incomplete")),
                UploadDecision::Pending(super::size(offset))
            );
            assert_eq!(
                fixture::retry(request, &entry),
                UploadReplay::Pending(RESOURCE, UploadMaxAge::INITIAL)
            );
            assert_eq!(
                entry.apply(super::access(), UploadAction::Offset, |_| panic!("read")),
                UploadDecision::Pending(super::size(offset))
            );
            let last = super::piece(offset, &COMPLETE[offset..], PieceEnd::Complete);
            assert_eq!(
                entry.apply(super::access(), last, |bytes| {
                    assert_eq!(bytes, COMPLETE);
                    INSPECTED
                }),
                UploadDecision::Verified(COMPLETE.to_vec())
            );
            assert_eq!(
                entry.apply(super::access(), last, |_| panic!("duplicate")),
                UploadDecision::Closed
            );
        }
    }
}

#[test]
fn a_complete_creation_returns_only_the_same_reference_on_replay() {
    let request = fixture::post();
    let (decision, entry) = fixture::first(request);
    assert_eq!(decision, UploadDecision::Verified(COMPLETE.to_vec()));
    for _ in 0..3 {
        assert_eq!(
            fixture::retry(request, &entry),
            UploadReplay::Stored(DOCUMENT.reference)
        );
    }
    assert_eq!(
        request.replay(super::access, |_| None),
        UploadReplay::Reconcile
    );
    let diagnostics = format!("{request:?} {entry:?}");
    assert!(!diagnostics.contains("secret-fixture"));
    assert!(!diagnostics.contains(&format!("{COMPLETE:?}")));
    assert!(!diagnostics.contains(&format!("{:?}", INSPECTED.digest.0)));
}

#[test]
fn the_same_operation_must_match_the_entire_creation() {
    let request = fixture::post();
    let (_, entry) = fixture::first(request);
    let declaration = request.declaration;
    for changed in [
        UploadPost {
            declaration: UploadDeclaration {
                media: UploadMedia::Odt,
                ..declaration
            },
            ..request
        },
        UploadPost {
            end: PieceEnd::More,
            ..request
        },
        UploadPost {
            declaration: UploadDeclaration {
                length: Bytes(1),
                ..declaration
            },
            ..request
        },
        UploadPost {
            declaration: UploadDeclaration {
                digest: RepresentationDigest([9; 32]),
                ..declaration
            },
            ..request
        },
    ] {
        assert_eq!(fixture::retry(changed, &entry), UploadReplay::KeyReuse);
    }
    for i in 0..COMPLETE.len() {
        let mut bytes = COMPLETE.to_vec();
        bytes[i] ^= 1;
        assert_eq!(
            fixture::retry(
                UploadPost {
                    bytes: &bytes,
                    ..request
                },
                &entry
            ),
            UploadReplay::KeyReuse
        );
        assert_eq!(
            fixture::retry(
                UploadPost {
                    bytes: &bytes[..i],
                    ..request
                },
                &entry
            ),
            UploadReplay::KeyReuse
        );
    }
    let mut other = DOCUMENT;
    other.reference.attachment = AttachmentId(88);
    let grants = [other, DOCUMENT];
    let both = || UploadAccess {
        grants: FileGrants {
            member: &grants,
            pairing: &grants,
        },
        ..super::access()
    };
    let changed = UploadPost {
        declaration: UploadDeclaration {
            request: other,
            ..declaration
        },
        ..request
    };
    assert_eq!(
        changed.replay(both, |_| Some(&entry)),
        UploadReplay::KeyReuse
    );
}

#[test]
fn check_the_original_grant_before_lookup_and_again_before_disclosure() {
    let request = fixture::post();
    let (_, entry) = fixture::first(request);
    let key = UploadKey {
        owner: super::access().owner,
        inventory: DOCUMENT.reference.inventory,
        operation: request.operation,
    };
    for denied in super::denied_access() {
        let mut calls = 0;
        let result = request.replay(
            || {
                calls += 1;
                if calls == 1 { super::access() } else { denied }
            },
            |observed| {
                assert_eq!(observed, key);
                Some(&entry)
            },
        );
        assert_eq!(result, UploadReplay::Denied);
        assert_eq!(calls, 2);
    }
    for denied in &super::denied_access()[..2] {
        assert_eq!(
            request.replay(|| *denied, |_| panic!("denied lookup")),
            UploadReplay::Denied
        );
    }
}

#[test]
fn a_different_owner_inventory_or_operation_cannot_claim_the_same_result() {
    let request = fixture::post();
    let (_, entry) = fixture::first(request);
    let foreign = || UploadAccess {
        owner: UploadOwner(80),
        ..super::access()
    };
    assert_eq!(
        request.replay(foreign, |_| Some(&entry)),
        UploadReplay::Denied
    );
    assert_eq!(
        fixture::retry(
            UploadPost {
                operation: UploadOperation(11),
                ..request
            },
            &entry
        ),
        UploadReplay::Denied
    );
    let mut other: FileTransfer = DOCUMENT;
    other.reference.inventory = InventoryId(80);
    let permissions = [other, DOCUMENT];
    let current = || UploadAccess {
        grants: FileGrants {
            member: &permissions,
            pairing: &permissions,
        },
        ..super::access()
    };
    let mut changed = request;
    changed.declaration.request = other;
    assert_eq!(
        changed.replay(current, |_| Some(&entry)),
        UploadReplay::Denied
    );
}

#[test]
fn retrying_creation_at_the_same_slot_never_processes_a_second_body() {
    for end in [PieceEnd::More, PieceEnd::Complete] {
        let request = UploadPost {
            end,
            ..fixture::post()
        };
        let mut slot = None;
        let result = request
            .submit(super::access(), &mut slot, RESOURCE, |_| INSPECTED)
            .unwrap();
        let original = if end == PieceEnd::More {
            UploadDecision::Pending(super::size(COMPLETE.len()))
        } else {
            UploadDecision::Verified(COMPLETE.to_vec())
        };
        assert_eq!(result, UploadSubmission::First(original));
        let confirmed = if end == PieceEnd::More {
            UploadReplay::Pending(RESOURCE, UploadMaxAge::INITIAL)
        } else {
            UploadReplay::Stored(DOCUMENT.reference)
        };
        let changed = UploadPost {
            bytes: b"different",
            ..request
        };
        for (next, expected) in [
            (request, confirmed),
            (changed, UploadReplay::KeyReuse),
            (request, confirmed),
        ] {
            let again = next
                .submit(super::access(), &mut slot, UploadId(99), |_| {
                    panic!("duplicate inspection")
                })
                .unwrap();
            assert_eq!(again, UploadSubmission::Replay(expected));
        }
    }
}

#[test]
fn rejected_creation_makes_no_record() {
    let mut slot = None;
    let incorrect = UploadPost {
        bytes: &[],
        ..fixture::post()
    };
    let result = incorrect
        .submit(super::access(), &mut slot, RESOURCE, |_| panic!("invalid"))
        .unwrap();
    assert_eq!(
        result,
        UploadSubmission::First(UploadDecision::LengthMismatch)
    );
    assert!(slot.is_none());
}
