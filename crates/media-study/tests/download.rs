// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Whole and resumed reads of an authorised immutable attachment.

#![cfg(test)]

use core::time::Duration;

use spwk_depot_media_study::api::{
    self, AttachmentId, Bytes, ClassifiedFile, Direction, DocumentCheck, Download,
    DownloadDecision, FileCategory, FileFormat, FileGrants, FileTransfer, Inspection, InventoryId,
    PieceEnd, Reference, RepresentationDigest, ResumeRange, StrongTag, Upload, UploadAccess,
    UploadAction, UploadDecision, UploadOwner,
};

const REQUEST: FileTransfer = FileTransfer {
    reference: Reference {
        inventory: InventoryId(5),
        attachment: AttachmentId(10),
    },
    category: FileCategory::Receipt,
    direction: Direction::Download,
};
const SOURCE: Download<'static> = Download {
    file: ClassifiedFile {
        reference: REQUEST.reference,
        category: REQUEST.category,
        format: FileFormat::Pdf(DocumentCheck::Clear),
        size: Bytes(6),
    },
    tag: StrongTag(2),
    digest: RepresentationDigest([9; 32]),
    bytes: b"abcdef",
};
const GRANTS: FileGrants<'static> = FileGrants {
    member: &[REQUEST],
    pairing: &[REQUEST],
};

fn range(first: u64, last: Option<u64>) -> ResumeRange {
    ResumeRange {
        tag: SOURCE.tag,
        first: Bytes(first),
        last: last.map(Bytes),
    }
}

fn read(request: Option<ResumeRange>) -> DownloadDecision<'static> {
    api::download(GRANTS, REQUEST, request, |reference| {
        assert_eq!(reference, REQUEST.reference);
        Some(SOURCE)
    })
}

#[test]
fn exact_tag_returns_inclusive_bytes_and_the_digest_of_the_whole_file() {
    for first in 0..6 {
        for last in [None, Some(first), Some(5), Some(6), Some(99_999_999)] {
            let DownloadDecision::Partial {
                first: start,
                last: end,
                total,
                digest,
                bytes,
            } = read(Some(range(first, last)))
            else {
                panic!("expected a partial response")
            };
            let upper = last.unwrap_or(5).min(5);
            assert_eq!(
                (start, end, total),
                (Bytes(first), Bytes(upper), SOURCE.file.size)
            );
            assert_eq!(digest, SOURCE.digest);
            let from = usize::try_from(first).unwrap();
            let through = usize::try_from(upper).unwrap();
            assert_eq!(bytes, &SOURCE.bytes[from..=through]);
            if last.is_none() {
                let whole = [&SOURCE.bytes[..from], bytes].concat();
                assert_eq!(whole, SOURCE.bytes);
            }
        }
    }
}

#[test]
fn changed_tag_ignores_the_range_even_past_the_new_end() {
    let stale = ResumeRange {
        tag: StrongTag(1),
        ..range(9, None)
    };
    for request in [None, Some(stale)] {
        let DownloadDecision::Whole { tag, digest, bytes } = read(request) else {
            panic!("expected complete file")
        };
        assert_eq!(
            (tag, digest, bytes),
            (SOURCE.tag, SOURCE.digest, SOURCE.bytes)
        );
    }
}

#[test]
fn unsatisfied_and_inverted_intervals_never_slice_or_disclose_the_body() {
    for invalid in [range(6, None), range(99_999_999, None), range(2, Some(1))] {
        assert!(matches!(
            read(Some(invalid)),
            DownloadDecision::RangeRejected
        ));
    }
}

#[test]
fn missing_rights_cannot_probe_the_range_or_touch_storage() {
    let general = FileTransfer {
        category: FileCategory::Document,
        ..REQUEST
    };
    for grants in [
        FileGrants {
            member: &[general],
            ..GRANTS
        },
        FileGrants {
            pairing: &[general],
            ..GRANTS
        },
    ] {
        assert!(matches!(
            api::download(grants, REQUEST, Some(range(7, None)), |_| panic!(
                "unexpected lookup"
            )),
            DownloadDecision::Denied
        ));
    }
    let upload = FileTransfer {
        direction: Direction::Upload,
        category: FileCategory::Document,
        ..REQUEST
    };
    let both = FileGrants {
        member: &[upload],
        pairing: &[upload],
    };
    assert!(matches!(
        api::download(both, upload, None, |_| panic!("unexpected lookup")),
        DownloadDecision::Denied
    ));
}

#[test]
fn the_approved_upload_can_resume_in_reverse_only_with_a_separate_read_grant() {
    let source = b"synthetic document";
    let write = FileTransfer {
        category: FileCategory::Document,
        direction: Direction::Upload,
        ..REQUEST
    };
    let read = FileTransfer {
        direction: Direction::Download,
        ..write
    };
    let writers = FileGrants {
        member: &[write],
        pairing: &[write],
    };
    let access = UploadAccess {
        owner: UploadOwner(1),
        grants: writers,
        age: Duration::ZERO,
    };
    let length = Bytes(u64::try_from(source.len()).expect("document length"));
    let mut session = Upload::begin(access, write, length, SOURCE.digest).expect("permitted");
    let action = UploadAction::Append {
        offset: Bytes(0),
        bytes: source,
        end: PieceEnd::Complete,
    };
    let UploadDecision::Verified(bytes) = session.apply(access, action, |body| {
        assert_eq!(body, source);
        Inspection {
            format: SOURCE.file.format,
            digest: SOURCE.digest,
        }
    }) else {
        panic!("complete upload")
    };
    let resume = Some(range(4, None));
    assert!(matches!(
        api::download(writers, read, resume, |_| panic!("unexpected lookup")),
        DownloadDecision::Denied
    ));
    let readers = FileGrants {
        member: &[read],
        pairing: &[read],
    };
    let response = api::download(readers, read, resume, |_| {
        Some(Download {
            file: ClassifiedFile {
                category: read.category,
                size: length,
                ..SOURCE.file
            },
            bytes: &bytes,
            ..SOURCE
        })
    });
    let DownloadDecision::Partial {
        first,
        bytes: suffix,
        digest,
        ..
    } = response
    else {
        panic!("resumed read")
    };
    assert_eq!(first, Bytes(4));
    assert_eq!(digest, SOURCE.digest);
    assert_eq!([&source[..4], suffix].concat(), source);
}

#[test]
fn recheck_the_resolved_version_before_exposing_bytes() {
    for bad in [
        None,
        Some(Download {
            bytes: b"abc",
            ..SOURCE
        }),
        Some(Download {
            file: ClassifiedFile {
                category: FileCategory::Document,
                ..SOURCE.file
            },
            ..SOURCE
        }),
        Some(Download {
            file: ClassifiedFile {
                format: FileFormat::Pdf(DocumentCheck::Script),
                ..SOURCE.file
            },
            ..SOURCE
        }),
        Some(Download {
            file: ClassifiedFile {
                reference: Reference {
                    inventory: InventoryId(6),
                    ..REQUEST.reference
                },
                ..SOURCE.file
            },
            ..SOURCE
        }),
    ] {
        assert!(matches!(
            api::download(GRANTS, REQUEST, Some(range(2, None)), |_| bad),
            DownloadDecision::Denied
        ));
    }
}
