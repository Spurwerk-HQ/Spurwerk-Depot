// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Interrupted exchange of synthetic attachment bytes with no transport or storage.

#![cfg(test)]

#[path = "upload/creation.rs"]
mod creation;
#[path = "upload/interim.rs"]
mod interim;
#[path = "upload/replay.rs"]
mod replay;

use core::time::Duration;

use spwk_depot_media_study::api::{
    AttachmentId, Bytes, Direction, DocumentCheck, FileCategory, FileFormat, FileGrants,
    FileTransfer, Inspection, InventoryId, PieceEnd, Reference, RepresentationDigest, Upload,
    UploadAccess, UploadAction, UploadDecision, UploadOwner, UploadRefusal,
};

const MIB: usize = 1024 * 1024;
const DOCUMENT: FileTransfer = FileTransfer {
    reference: Reference {
        inventory: InventoryId(1),
        attachment: AttachmentId(10),
    },
    category: FileCategory::Document,
    direction: Direction::Upload,
};
const INSPECTED: Inspection = Inspection {
    format: FileFormat::Pdf(DocumentCheck::Clear),
    digest: RepresentationDigest([7; 32]),
};

fn access() -> UploadAccess<'static> {
    UploadAccess {
        owner: UploadOwner(1),
        grants: FileGrants {
            member: &[DOCUMENT],
            pairing: &[DOCUMENT],
        },
        age: Duration::ZERO,
    }
}

fn upload(length: usize) -> Upload {
    Upload::begin(access(), DOCUMENT, size(length), INSPECTED.digest).expect("permitted document")
}

fn size(length: usize) -> Bytes {
    Bytes(u64::try_from(length).expect("size"))
}

fn piece(offset: usize, bytes: &[u8], end: PieceEnd) -> UploadAction<'_> {
    UploadAction::Append {
        offset: size(offset),
        bytes,
        end,
    }
}

fn uninspected(
    session: &mut Upload,
    auth: UploadAccess<'_>,
    action: UploadAction<'_>,
) -> UploadDecision {
    session.apply(auth, action, |_| panic!("unexpected inspection"))
}

#[test]
fn resume_after_ten_mebibytes_only_sends_the_missing_suffix() {
    let mut session = upload(50 * MIB);
    let mut block = vec![0; MIB];
    for index in 0_u8..50 {
        let offset = usize::from(index) * MIB;
        if index == 10 {
            assert_eq!(
                uninspected(&mut session, access(), UploadAction::Offset),
                UploadDecision::Pending(size(offset))
            );
            for stale in [offset - 1, offset + 1] {
                assert_eq!(
                    uninspected(&mut session, access(), piece(stale, &block, PieceEnd::More)),
                    UploadDecision::OffsetMismatch(size(offset))
                );
            }
        }
        block.fill(index);
        if index == 49 {
            let result = session.apply(
                access(),
                piece(offset, &block, PieceEnd::Complete),
                |file| {
                    assert_eq!(file.len(), 50 * MIB);
                    for (n, chunk) in file.as_chunks::<MIB>().0.iter().enumerate() {
                        let marker = u8::try_from(n).expect("marker");
                        assert!(chunk.iter().all(|byte| *byte == marker), "block {n}");
                    }
                    INSPECTED
                },
            );
            let UploadDecision::Verified(file) = result else {
                panic!("missing document")
            };
            assert_eq!(file.len(), 50 * MIB);
        } else {
            assert_eq!(
                uninspected(
                    &mut session,
                    access(),
                    piece(offset, &block, PieceEnd::More)
                ),
                UploadDecision::Pending(size(offset + MIB))
            );
        }
    }
    assert_eq!(
        uninspected(&mut session, access(), UploadAction::Offset),
        UploadDecision::Closed
    );
}

#[test]
fn interrupted_final_piece_needs_explicit_completion_even_at_full_length() {
    let mut session = upload(3);
    assert_eq!(
        uninspected(
            &mut session,
            access(),
            piece(0, b"abc", PieceEnd::Interrupted)
        ),
        UploadDecision::Pending(Bytes(3))
    );
    assert_eq!(
        session.apply(access(), piece(3, b"", PieceEnd::Complete), |file| {
            assert_eq!(file, b"abc");
            INSPECTED
        }),
        UploadDecision::Verified(b"abc".to_vec())
    );
    assert_eq!(
        uninspected(&mut session, access(), piece(3, b"", PieceEnd::Complete)),
        UploadDecision::Closed
    );
}

#[test]
fn overrun_or_failed_inspection_never_leaves_a_resumable_prefix() {
    let mut session = upload(2);
    assert_eq!(
        uninspected(&mut session, access(), piece(0, b"abc", PieceEnd::More)),
        UploadDecision::LengthMismatch
    );
    assert_eq!(
        uninspected(&mut session, access(), UploadAction::Offset),
        UploadDecision::Closed
    );
    for (inspection, expected) in [
        (
            Inspection {
                digest: RepresentationDigest([8; 32]),
                ..INSPECTED
            },
            UploadDecision::DigestMismatch,
        ),
        (
            Inspection {
                format: FileFormat::Docx(DocumentCheck::Macro),
                ..INSPECTED
            },
            UploadDecision::Unsupported,
        ),
        (
            Inspection {
                format: FileFormat::Jpeg,
                ..INSPECTED
            },
            UploadDecision::Unsupported,
        ),
    ] {
        let mut session = upload(3);
        assert_eq!(
            session.apply(access(), piece(0, b"abc", PieceEnd::Complete), |_| {
                inspection
            }),
            expected
        );
        assert_eq!(
            uninspected(&mut session, access(), UploadAction::Offset),
            UploadDecision::Closed
        );
    }
}

fn denied_access() -> [UploadAccess<'static>; 3] {
    let mut wrong_member = access();
    wrong_member.grants.member = &[];
    let mut revoked = access();
    revoked.grants.pairing = &[];
    let other = UploadAccess {
        owner: UploadOwner(2),
        ..access()
    };
    [wrong_member, revoked, other]
}

#[test]
fn upload_recovery_matrix() -> std::io::Result<()> {
    use core::fmt::Write as _;
    use std::io::{self, Write as _};

    const FILE: &[u8] = b"abcdefgh";
    let mut trace = String::new();
    for prefix in 0..=FILE.len() {
        let mut session = upload(FILE.len());
        let interrupted = piece(0, &FILE[..prefix], PieceEnd::Interrupted);
        assert_eq!(
            uninspected(&mut session, access(), interrupted),
            UploadDecision::Pending(size(prefix))
        );

        let stale = usize::from(prefix == 0);
        let query = UploadAction::Offset;
        let more = piece(stale, &FILE[stale..=stale], PieceEnd::More);
        let last = piece(stale, &FILE[stale..], PieceEnd::Complete);
        let mut observe = |auth, action| uninspected(&mut session, auth, action);
        let UploadDecision::Pending(Bytes(current)) = observe(access(), query) else {
            panic!("missing authorised offset");
        };
        assert_eq!(Bytes(current), size(prefix));
        write!(trace, "P{current}").unwrap();
        for action in [more, last] {
            let UploadDecision::OffsetMismatch(Bytes(actual)) = observe(access(), action) else {
                panic!("stale piece did not report the expected offset");
            };
            assert_eq!(actual, current);
            write!(trace, "M{actual}").unwrap();
        }
        for auth in denied_access() {
            for action in [query, last] {
                assert_eq!(observe(auth, action), UploadDecision::Denied);
                trace.push('D');
            }
        }
        assert_eq!(
            observe(access(), query),
            UploadDecision::Pending(Bytes(current))
        );
        write!(trace, "P{current}").unwrap();
        let expired = UploadAccess {
            age: Duration::from_hours(24),
            ..access()
        };
        assert_eq!(observe(expired, query), UploadDecision::Expired);
        trace.push('E');
    }
    writeln!(io::stdout().lock(), "upload-recovery-v1 {trace}")
}

#[test]
fn foreign_owner_and_lost_rights_hide_the_offset_and_cannot_cancel_or_finish() {
    let mut session = upload(1);
    for unauthorised in denied_access() {
        for action in [
            UploadAction::Offset,
            UploadAction::Cancel,
            piece(0, b"x", PieceEnd::Complete),
        ] {
            assert_eq!(
                uninspected(&mut session, unauthorised, action),
                UploadDecision::Denied
            );
        }
    }
    assert_eq!(
        uninspected(&mut session, access(), UploadAction::Cancel),
        UploadDecision::Cancelled
    );
    assert_eq!(
        uninspected(&mut session, access(), UploadAction::Offset),
        UploadDecision::Closed
    );
}

#[test]
fn partial_progress_cannot_extend_the_original_day() {
    let mut session = upload(2);
    let mut auth = access();
    auth.age = Duration::from_hours(24) - Duration::from_nanos(1);
    assert_eq!(
        uninspected(&mut session, auth, piece(0, b"a", PieceEnd::More)),
        UploadDecision::Pending(Bytes(1))
    );
    assert_eq!(
        uninspected(&mut session, access(), UploadAction::Offset),
        UploadDecision::Denied
    );
    auth.age = Duration::from_hours(24);
    assert_eq!(
        uninspected(&mut session, auth, piece(1, b"b", PieceEnd::Complete)),
        UploadDecision::Expired
    );
    assert_eq!(
        uninspected(&mut session, access(), UploadAction::Offset),
        UploadDecision::Closed
    );
}

#[test]
fn creation_checks_rights_before_size_even_for_read_only_evidence() {
    for request in [
        FileTransfer {
            direction: Direction::Download,
            ..DOCUMENT
        },
        FileTransfer {
            category: FileCategory::Receipt,
            ..DOCUMENT
        },
        FileTransfer {
            category: FileCategory::WarrantyFile,
            ..DOCUMENT
        },
    ] {
        let grants = FileGrants {
            member: &[request],
            pairing: &[request],
        };
        let auth = UploadAccess { grants, ..access() };
        assert_eq!(
            Upload::begin(auth, request, Bytes(0), INSPECTED.digest).unwrap_err(),
            UploadRefusal::Denied
        );
    }
    let photo = FileTransfer {
        category: FileCategory::Photo,
        ..DOCUMENT
    };
    let grants = FileGrants {
        member: &[photo],
        pairing: &[photo],
    };
    let auth = UploadAccess { grants, ..access() };
    assert!(Upload::begin(auth, photo, size(20 * MIB), INSPECTED.digest).is_ok());
    assert_eq!(
        Upload::begin(auth, photo, size(20 * MIB + 1), INSPECTED.digest).unwrap_err(),
        UploadRefusal::InvalidSize
    );
    assert_eq!(
        Upload::begin(access(), photo, Bytes(1), INSPECTED.digest).unwrap_err(),
        UploadRefusal::Denied
    );
}

#[test]
fn a_dropped_piece_preserves_only_the_contiguous_prefix() {
    let mut session = upload(5);
    let partial = piece(0, b"abc", PieceEnd::Interrupted);
    assert_eq!(
        uninspected(&mut session, access(), partial),
        UploadDecision::Pending(Bytes(3))
    );
    assert_eq!(
        uninspected(&mut session, access(), UploadAction::Offset),
        UploadDecision::Pending(Bytes(3))
    );
    let result = session.apply(access(), piece(3, b"de", PieceEnd::Complete), |file| {
        assert_eq!(file, b"abcde");
        INSPECTED
    });
    assert_eq!(result, UploadDecision::Verified(b"abcde".to_vec()));
    for diagnostic in [
        format!("{partial:?}"),
        format!("{session:?}"),
        format!("{result:?}"),
    ] {
        assert!(!diagnostic.contains("97, 98, 99"));
    }
}

#[test]
fn reject_invalid_sizes_before_allocating_or_advancing() {
    for size in [Bytes(0), size(50 * MIB + 1), Bytes(u64::MAX)] {
        assert!(Upload::begin(access(), DOCUMENT, size, INSPECTED.digest).is_err());
    }
    let mut session = upload(2 * MIB);
    let large = vec![1; MIB + 1];
    assert_eq!(
        uninspected(&mut session, access(), piece(0, &large, PieceEnd::More)),
        UploadDecision::PieceTooLarge
    );
    assert_eq!(
        uninspected(&mut session, access(), UploadAction::Offset),
        UploadDecision::Pending(Bytes(0))
    );
    assert_eq!(
        uninspected(&mut session, access(), piece(0, b"a", PieceEnd::Complete)),
        UploadDecision::LengthMismatch
    );
}
