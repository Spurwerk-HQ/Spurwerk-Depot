// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Interim replies are observable only during an authorised, version-matched write.

use core::cell::Cell;

use spwk_depot_media_study::api::{
    FileCategory, UploadDecision, UploadId, UploadInterim, UploadMedia, UploadOperation,
    UploadPost, UploadReplay, UploadSubmission, UploadVersion,
};

use super::{
    INSPECTED, MIB, PieceEnd, UploadAction, access, creation::declaration, denied_access, piece,
    size, uninspected, upload,
};

const VERSION: Option<UploadVersion> = Some(UploadVersion(11));
const RESOURCE: UploadId = UploadId(42);

fn request(length: usize, first: &[u8]) -> UploadPost<'_> {
    UploadPost {
        operation: UploadOperation(7),
        declaration: declaration(length),
        media: UploadMedia::Pdf,
        bytes: first,
        end: PieceEnd::More,
    }
}

#[test]
fn announcement_and_append_progress_precede_the_final_inspection() {
    const DATA: &[u8] = b"abcdefgh";
    for cut in 0..=DATA.len() {
        let (first, rest) = DATA.split_at(cut);
        let mut announcement = None;
        let mut pending = None;
        let post = request(DATA.len(), first);
        let decision = post
            .submit_reporting(
                access(),
                &mut pending,
                RESOURCE,
                VERSION,
                |reply| announcement = Some(reply),
                |_| panic!("incomplete"),
            )
            .unwrap();
        assert_eq!(
            decision,
            UploadSubmission::First(UploadDecision::Pending(size(cut)))
        );
        let repeated = post
            .submit_reporting(
                access(),
                &mut pending,
                UploadId(99),
                VERSION,
                |_| panic!("duplicate announcement"),
                |_| panic!("duplicate inspection"),
            )
            .unwrap();
        assert_eq!(
            repeated,
            UploadSubmission::Replay(UploadReplay::Pending(RESOURCE))
        );
        assert_eq!(
            announcement,
            Some(UploadInterim::Creation {
                resource: RESOURCE,
                category: FileCategory::Document,
                offset: size(cut),
            })
        );
        let progress = Cell::new(None);
        let mut session = pending.unwrap();
        let decision = session.apply_reporting(
            access(),
            piece(cut, rest, PieceEnd::Complete),
            VERSION,
            |reply| progress.set(Some(reply)),
            |bytes| {
                assert_eq!(
                    progress.get(),
                    Some(UploadInterim::Append {
                        offset: size(DATA.len())
                    })
                );
                assert_eq!(bytes, DATA);
                INSPECTED
            },
        );
        assert_eq!(decision, UploadDecision::Verified(DATA.to_vec()));
        assert_eq!(
            session.apply(access(), UploadAction::Offset, |_| panic!("inspection")),
            UploadDecision::Closed
        );
    }
}

#[test]
fn a_missing_or_mismatched_version_never_emits_an_interim_reply() {
    for version in [
        None,
        Some(UploadVersion(10)),
        Some(UploadVersion(12)),
        Some(UploadVersion(16)),
    ] {
        let mut pending = None;
        let decision = request(2, b"a")
            .submit_reporting(
                access(),
                &mut pending,
                RESOURCE,
                version,
                |_| panic!("announcement"),
                |_| panic!("inspection"),
            )
            .unwrap();
        assert_eq!(
            decision,
            UploadSubmission::First(UploadDecision::Pending(size(1)))
        );
        assert_eq!(
            pending.unwrap().apply_reporting(
                access(),
                piece(1, b"b", PieceEnd::More),
                version,
                |_| panic!("progress"),
                |_| panic!("inspection")
            ),
            UploadDecision::Pending(size(2))
        );
    }
}

#[test]
fn access_loss_and_invalid_actions_cannot_reveal_progress() {
    let mut session = upload(MIB + 2);
    let oversized = vec![0; MIB + 1];
    let mut silent = |auth, action| {
        session.apply_reporting(
            auth,
            action,
            VERSION,
            |_| panic!("progress"),
            |_| panic!("inspection"),
        )
    };
    for denied in denied_access() {
        assert_eq!(
            silent(denied, piece(0, b"x", PieceEnd::More)),
            UploadDecision::Denied
        );
    }
    assert_eq!(
        silent(access(), UploadAction::Offset),
        UploadDecision::Pending(size(0))
    );
    assert_eq!(
        silent(access(), piece(1, b"x", PieceEnd::More)),
        UploadDecision::OffsetMismatch(size(0))
    );
    assert_eq!(
        silent(access(), piece(0, &oversized, PieceEnd::More)),
        UploadDecision::PieceTooLarge
    );
    assert_eq!(
        silent(access(), UploadAction::Cancel),
        UploadDecision::Cancelled
    );
    assert_eq!(
        silent(access(), piece(0, b"x", PieceEnd::More)),
        UploadDecision::Closed
    );
}

#[test]
fn refused_creation_and_expired_append_emit_no_progress() {
    let [member_removed, pairing_removed, _] = denied_access();
    for denied in [member_removed, pairing_removed] {
        let mut slot = None;
        let result = request(2, b"x").submit_reporting(
            denied,
            &mut slot,
            RESOURCE,
            VERSION,
            |_| panic!("announcement"),
            |_| panic!("inspection"),
        );
        assert_eq!(result, Err(super::UploadRefusal::Denied));
        assert!(slot.is_none());
    }
    let mut session = upload(2);
    let expired = super::UploadAccess {
        age: core::time::Duration::from_hours(24),
        ..access()
    };
    assert_eq!(
        session.apply_reporting(
            expired,
            piece(0, b"x", PieceEnd::More),
            VERSION,
            |_| panic!("expired"),
            |_| panic!("inspection"),
        ),
        UploadDecision::Expired
    );
}

#[test]
fn an_interrupted_append_reports_only_the_accepted_prefix() {
    let mut session = upload(4);
    assert_eq!(
        uninspected(&mut session, access(), piece(0, b"a", PieceEnd::More)),
        UploadDecision::Pending(size(1))
    );
    let mut seen = None;
    let result = session.apply_reporting(
        access(),
        piece(1, b"bc", PieceEnd::Interrupted),
        VERSION,
        |reply| seen = Some(reply),
        |_| panic!("inspection"),
    );
    assert_eq!(seen, Some(UploadInterim::Append { offset: size(3) }));
    assert_eq!(result, UploadDecision::Pending(size(3)));
    assert_eq!(
        uninspected(&mut session, access(), UploadAction::Offset),
        result
    );
    assert_eq!(
        session.apply(access(), piece(3, b"d", PieceEnd::Complete), |_| INSPECTED),
        UploadDecision::Verified(b"abcd".to_vec())
    );
}

#[test]
fn a_progress_report_is_not_proof_of_storage() {
    let mut session = upload(2);
    let mut seen = None;
    let decision = session.apply_reporting(
        access(),
        piece(0, b"xy", PieceEnd::Complete),
        VERSION,
        |reply| seen = Some(reply),
        |_| {
            let mut bad = INSPECTED;
            bad.digest.0[0] ^= 1;
            bad
        },
    );
    assert_eq!(seen, Some(UploadInterim::Append { offset: size(2) }));
    assert_eq!(decision, UploadDecision::DigestMismatch);
    assert_eq!(
        uninspected(&mut session, access(), UploadAction::Offset),
        UploadDecision::Closed
    );
}
