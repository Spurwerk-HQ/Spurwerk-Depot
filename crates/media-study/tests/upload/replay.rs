// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Replay a delivered upload creation whose response was lost.

use core::time::Duration;

use spwk_depot_media_study::api::{
    AttachmentId, Bytes, FileGrants, FileTransfer, InventoryId, PieceEnd, RepresentationDigest,
    UploadAccess, UploadAction, UploadDecision, UploadDeclaration, UploadId, UploadKey,
    UploadMedia, UploadOperation, UploadOwner, UploadPost, UploadRecord, UploadReplay,
    UploadSubmission,
};

use super::{DOCUMENT, INSPECTED, access, denied_access, piece, size};

const RESOURCE: UploadId = UploadId(11);
const COMPLETE: &[u8] = b"secret-fixture";

fn post() -> UploadPost<'static> {
    UploadPost {
        operation: UploadOperation(10),
        declaration: UploadDeclaration {
            request: DOCUMENT,
            length: size(COMPLETE.len()),
            digest: INSPECTED.digest,
        },
        media: UploadMedia::Pdf,
        bytes: COMPLETE,
        end: PieceEnd::Complete,
    }
}

fn first(request: UploadPost<'static>) -> (UploadDecision, UploadRecord<'static>) {
    let mut slot = None;
    let UploadSubmission::First(decision) = request
        .submit(access(), &mut slot, RESOURCE, |bytes| {
            assert_eq!(bytes, COMPLETE);
            INSPECTED
        })
        .unwrap()
    else {
        panic!("expected first request")
    };
    (decision, slot.expect("accepted creation"))
}

fn retry(post: UploadPost<'_>, entry: &UploadRecord<'_>) -> UploadReplay {
    post.replay(access, |_| Some(entry))
}

#[test]
fn repeating_the_first_request_preserves_every_advanced_prefix() {
    for initial in 0..=COMPLETE.len() {
        let request = UploadPost {
            bytes: &COMPLETE[..initial],
            end: PieceEnd::More,
            ..post()
        };
        for offset in initial..=COMPLETE.len() {
            let (decision, mut entry) = first(request);
            assert_eq!(decision, UploadDecision::Pending(size(initial)));
            assert_eq!(retry(request, &entry), UploadReplay::Pending(RESOURCE));
            let suffix = piece(initial, &COMPLETE[initial..offset], PieceEnd::More);
            assert_eq!(
                entry.apply(access(), suffix, |_| panic!("incomplete")),
                UploadDecision::Pending(size(offset))
            );
            assert_eq!(retry(request, &entry), UploadReplay::Pending(RESOURCE));
            assert_eq!(
                entry.apply(access(), UploadAction::Offset, |_| panic!("read")),
                UploadDecision::Pending(size(offset))
            );
            let last = piece(offset, &COMPLETE[offset..], PieceEnd::Complete);
            assert_eq!(
                entry.apply(access(), last, |bytes| {
                    assert_eq!(bytes, COMPLETE);
                    INSPECTED
                }),
                UploadDecision::Verified(COMPLETE.to_vec())
            );
            assert_eq!(
                entry.apply(access(), last, |_| panic!("duplicate")),
                UploadDecision::Closed
            );
        }
    }
}

#[test]
fn a_complete_creation_returns_only_the_same_reference_on_replay() {
    let request = post();
    let (decision, entry) = first(request);
    assert_eq!(decision, UploadDecision::Verified(COMPLETE.to_vec()));
    for _ in 0..3 {
        assert_eq!(
            retry(request, &entry),
            UploadReplay::Stored(DOCUMENT.reference)
        );
    }
    assert_eq!(request.replay(access, |_| None), UploadReplay::Reconcile);
    let diagnostics = format!("{request:?} {entry:?}");
    assert!(!diagnostics.contains("secret-fixture"));
    assert!(!diagnostics.contains(&format!("{COMPLETE:?}")));
    assert!(!diagnostics.contains(&format!("{:?}", INSPECTED.digest.0)));
}

#[test]
fn the_same_operation_must_match_the_entire_creation() {
    let request = post();
    let (_, entry) = first(request);
    let declaration = request.declaration;
    for changed in [
        UploadPost {
            media: UploadMedia::Odt,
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
        assert_eq!(retry(changed, &entry), UploadReplay::KeyReuse);
    }
    for i in 0..COMPLETE.len() {
        let mut bytes = COMPLETE.to_vec();
        bytes[i] ^= 1;
        assert_eq!(
            retry(
                UploadPost {
                    bytes: &bytes,
                    ..request
                },
                &entry
            ),
            UploadReplay::KeyReuse
        );
        assert_eq!(
            retry(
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
        ..access()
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
    let request = post();
    let (_, entry) = first(request);
    let key = UploadKey {
        owner: access().owner,
        inventory: DOCUMENT.reference.inventory,
        operation: request.operation,
    };
    for denied in denied_access() {
        let mut calls = 0;
        let result = request.replay(
            || {
                calls += 1;
                if calls == 1 { access() } else { denied }
            },
            |observed| {
                assert_eq!(observed, key);
                Some(&entry)
            },
        );
        assert_eq!(result, UploadReplay::Denied);
        assert_eq!(calls, 2);
    }
    for denied in &denied_access()[..2] {
        assert_eq!(
            request.replay(|| *denied, |_| panic!("denied lookup")),
            UploadReplay::Denied
        );
    }
}

#[test]
fn a_different_owner_inventory_or_operation_cannot_claim_the_same_result() {
    let request = post();
    let (_, entry) = first(request);
    let foreign = || UploadAccess {
        owner: UploadOwner(80),
        ..access()
    };
    assert_eq!(
        request.replay(foreign, |_| Some(&entry)),
        UploadReplay::Denied
    );
    assert_eq!(
        retry(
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
        ..access()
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
        let request = UploadPost { end, ..post() };
        let mut slot = None;
        let result = request
            .submit(access(), &mut slot, RESOURCE, |_| INSPECTED)
            .unwrap();
        let original = if end == PieceEnd::More {
            UploadDecision::Pending(size(COMPLETE.len()))
        } else {
            UploadDecision::Verified(COMPLETE.to_vec())
        };
        assert_eq!(result, UploadSubmission::First(original));
        let confirmed = if end == PieceEnd::More {
            UploadReplay::Pending(RESOURCE)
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
                .submit(access(), &mut slot, UploadId(99), |_| {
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
        ..post()
    };
    let result = incorrect
        .submit(access(), &mut slot, RESOURCE, |_| panic!("invalid"))
        .unwrap();
    assert_eq!(
        result,
        UploadSubmission::First(UploadDecision::LengthMismatch)
    );
    assert!(slot.is_none());
}

#[test]
fn the_clock_cannot_reverse_while_fetching_a_receipt() {
    let request = post();
    let (_, mut entry) = first(request);
    let mut ages = [Duration::from_secs(3), Duration::from_secs(2)].into_iter();
    let current = || UploadAccess {
        age: ages.next().unwrap(),
        ..access()
    };
    assert_eq!(
        request.replay(current, |_| Some(&entry)),
        UploadReplay::Denied
    );
    for denied in denied_access() {
        assert_eq!(
            entry.apply(denied, UploadAction::Offset, |_| panic!("denied")),
            UploadDecision::Denied
        );
    }
    assert_eq!(
        entry.apply(access(), UploadAction::Offset, |_| panic!("verified")),
        UploadDecision::Closed
    );
}

#[test]
fn a_retry_cannot_renew_or_revive_an_upload() {
    let request = UploadPost {
        bytes: b"",
        end: PieceEnd::More,
        ..post()
    };
    let (_, mut entry) = first(request);
    let deadline = Duration::from_hours(24);
    let before = || UploadAccess {
        age: deadline.checked_sub(Duration::from_nanos(1)).unwrap(),
        ..access()
    };
    let at = || UploadAccess {
        age: deadline,
        ..access()
    };
    assert_eq!(
        request.replay(before, |_| Some(&entry)),
        UploadReplay::Pending(RESOURCE)
    );
    assert_eq!(request.replay(at, |_| Some(&entry)), UploadReplay::Expired);
    assert_eq!(
        entry.apply(at(), UploadAction::Offset, |_| panic!("expired")),
        UploadDecision::Expired
    );
    let (_, mut cancelled) = first(request);
    assert_eq!(
        cancelled.apply(access(), UploadAction::Cancel, |_| panic!("cancel")),
        UploadDecision::Cancelled
    );
    assert_eq!(retry(request, &cancelled), UploadReplay::Reconcile);
    assert_eq!(
        request.replay(at, |_| Some(&cancelled)),
        UploadReplay::Reconcile
    );
    let (_, stored) = first(post());
    assert_eq!(
        post().replay(at, |_| Some(&stored)),
        UploadReplay::Reconcile
    );
}
