// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Creation requests can already carry part or all of an attachment.

use spwk_depot_media_study::api::{
    DocumentCheck, FileFormat, Inspection, UploadDecision, UploadDeclaration,
};

use super::{
    DOCUMENT, INSPECTED, MIB, PieceEnd, RepresentationDigest, UploadAction, UploadRefusal, access,
    denied_access, piece, size, uninspected,
};

pub(super) fn declaration(length: usize) -> UploadDeclaration {
    UploadDeclaration {
        request: DOCUMENT,
        length: size(length),
        digest: INSPECTED.digest,
    }
}

#[test]
fn every_creation_prefix_can_resume_without_repeating_bytes() {
    const DATA: &[u8] = b"abcdefgh";
    for end in [PieceEnd::More, PieceEnd::Interrupted] {
        for offset in 0..=DATA.len() {
            let (prefix, rest) = DATA.split_at(offset);
            let (decision, session) = declaration(DATA.len())
                .receive(access(), prefix, end, |_| panic!("premature inspection"))
                .unwrap();
            assert_eq!(decision, UploadDecision::Pending(size(offset)));
            let mut session = session.expect("resumable prefix");
            for denied in denied_access() {
                assert_eq!(
                    uninspected(&mut session, denied, UploadAction::Offset),
                    UploadDecision::Denied
                );
            }
            assert_eq!(
                uninspected(&mut session, access(), UploadAction::Offset),
                decision
            );
            let decision =
                session.apply(access(), piece(offset, rest, PieceEnd::Complete), |file| {
                    assert_eq!(file, DATA);
                    INSPECTED
                });
            assert_eq!(decision, UploadDecision::Verified(DATA.to_vec()));
        }
    }
}

#[test]
fn a_complete_first_request_is_verified_once_without_a_resumable_handle() {
    let file = vec![7; MIB];
    let (decision, session) = declaration(MIB)
        .receive(access(), &file, PieceEnd::Complete, |assembled| {
            assert_eq!(assembled, file);
            INSPECTED
        })
        .unwrap();
    assert!(session.is_none());
    assert_eq!(decision, UploadDecision::Verified(file));
}

#[test]
fn rejection_on_creation_never_exposes_a_resumable_handle() {
    let too_large = vec![0; MIB + 1];
    for (length, data, end, expected) in [
        (
            MIB + 1,
            too_large.as_slice(),
            PieceEnd::More,
            UploadDecision::PieceTooLarge,
        ),
        (
            MIB + 1,
            too_large.as_slice(),
            PieceEnd::Complete,
            UploadDecision::PieceTooLarge,
        ),
        (
            1,
            b"ab",
            PieceEnd::Interrupted,
            UploadDecision::LengthMismatch,
        ),
        (2, b"a", PieceEnd::Complete, UploadDecision::LengthMismatch),
    ] {
        let (decision, session) = declaration(length)
            .receive(access(), data, end, |_| panic!("invalid length"))
            .unwrap();
        assert_eq!(decision, expected);
        assert!(session.is_none());
    }
}

#[test]
fn a_complete_first_request_cannot_skip_document_inspection() {
    for format in [
        FileFormat::Jpeg,
        FileFormat::Pdf(DocumentCheck::Unverified),
        FileFormat::Odt(DocumentCheck::Script),
        FileFormat::Xlsx(DocumentCheck::Macro),
    ] {
        let (decision, session) = declaration(1)
            .receive(access(), b"a", PieceEnd::Complete, |_| Inspection {
                format,
                ..INSPECTED
            })
            .unwrap();
        assert_eq!(decision, UploadDecision::Unsupported);
        assert!(session.is_none());
    }
}

#[test]
fn creation_checks_permissions_and_content_before_releasing_bytes() {
    let [member, pairing, _other] = denied_access();
    for denied in [member, pairing] {
        let result = declaration(0).receive(denied, b"a", PieceEnd::Complete, |_| panic!("denied"));
        assert_eq!(result.unwrap_err(), UploadRefusal::Denied);
    }
    let incorrect = UploadDeclaration {
        digest: RepresentationDigest([0; 32]),
        ..declaration(1)
    };
    let (decision, session) = incorrect
        .receive(access(), b"a", PieceEnd::Complete, |_| INSPECTED)
        .unwrap();
    assert_eq!(decision, UploadDecision::DigestMismatch);
    assert!(session.is_none());
}
