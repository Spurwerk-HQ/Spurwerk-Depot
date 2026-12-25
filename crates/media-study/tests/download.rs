// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Whole and resumed reads of an authorised immutable attachment.

#![cfg(test)]

#[path = "download/recovery.rs"]
mod recovery;

use core::time::Duration;

use spwk_depot_media_study::api::{
    self, AttachmentId, Bytes, ClassifiedFile, Direction, DocumentCheck, Download,
    DownloadDecision, FileCategory, FileFormat, FileGrants, FileTransfer, Inspection, InventoryId,
    PieceEnd, Reference, RepresentationDigest, ResumeRange, StrongTag, UploadAccess, UploadAction,
    UploadDecision, UploadDeclaration, UploadMedia, UploadOwner,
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
    digest: RepresentationDigest([
        0xbe, 0xf5, 0x7e, 0xc7, 0xf5, 0x3a, 0x6d, 0x40, 0xbe, 0xb6, 0x40, 0xa7, 0x80, 0xa6, 0x39,
        0xc8, 0x3b, 0xc2, 0x9a, 0xc8, 0xa9, 0x81, 0x6f, 0x1f, 0xc6, 0xc5, 0xc6, 0xdc, 0xd9, 0x3c,
        0x47, 0x21,
    ]),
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

fn checked_interval(first: u64, last: Option<u64>) -> &'static [u8] {
    let DownloadDecision::Partial {
        tag,
        first: start,
        last: end,
        total,
        digest,
        bytes,
    } = read(Some(range(first, last)))
    else {
        panic!("expected a partial response");
    };
    let final_byte = SOURCE.file.size.0 - 1;
    let upper = last.unwrap_or(final_byte).min(final_byte);
    assert_eq!(
        (start, end, total),
        (Bytes(first), Bytes(upper), SOURCE.file.size)
    );
    assert_eq!((tag, digest), (SOURCE.tag, SOURCE.digest));
    let from = usize::try_from(first).expect("fixture start");
    let through = usize::try_from(upper).expect("fixture end");
    assert_eq!(bytes, &SOURCE.bytes[from..=through]);
    bytes
}

fn checked_whole(request: Option<ResumeRange>) -> &'static [u8] {
    let DownloadDecision::Whole { tag, digest, bytes } = read(request) else {
        panic!("expected complete file");
    };
    assert_eq!(
        (tag, digest, bytes),
        (SOURCE.tag, SOURCE.digest, SOURCE.bytes)
    );
    bytes
}

fn stale_range(offset: u64) -> ResumeRange {
    ResumeRange {
        tag: StrongTag(1),
        ..range(offset, None)
    }
}

#[test]
fn receipt_responses() -> std::io::Result<()> {
    use std::io::Write as _;

    let mut bodies = Vec::new();
    for offset in 0..SOURCE.file.size.0 {
        bodies.extend_from_slice(checked_interval(offset, None));
    }
    for offset in 1..=SOURCE.file.size.0 + 1 {
        bodies.extend_from_slice(checked_whole(Some(stale_range(offset))));
    }
    let mut output = std::io::stdout().lock();
    output.write_all(b"receipt-v1 ")?;
    output.write_all(&bodies)?;
    writeln!(output)
}

#[test]
fn exact_tag_returns_inclusive_bytes_and_the_digest_of_the_whole_file() {
    for first in 0..SOURCE.file.size.0 {
        for last in [None, Some(first), Some(5), Some(6), Some(99_999_999)] {
            let bytes = checked_interval(first, last);
            if last.is_none() {
                let from = usize::try_from(first).expect("fixture start");
                let whole = [&SOURCE.bytes[..from], bytes].concat();
                assert_eq!(whole, SOURCE.bytes);
            }
        }
    }
}

#[test]
fn changed_tag_ignores_the_range_even_past_the_new_end() {
    assert_eq!(checked_whole(Some(stale_range(9))), checked_whole(None));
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
    let document_digest = RepresentationDigest([
        0xe2, 0x63, 0x9d, 0x66, 0xc3, 0xa7, 0x47, 0xf3, 0x94, 0x89, 0xb5, 0x84, 0x2b, 0x88, 0x9a,
        0x33, 0x48, 0x4a, 0xc0, 0x8b, 0x25, 0xed, 0x74, 0xb7, 0x16, 0x55, 0xc5, 0x69, 0xef, 0xd9,
        0x3a, 0xb7,
    ]);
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
    let mut session = UploadDeclaration {
        request: write,
        media: UploadMedia::Pdf,
        length,
        digest: document_digest,
    }
    .begin(access)
    .expect("permitted");
    let action = UploadAction::Append {
        offset: Bytes(0),
        bytes: source,
        end: PieceEnd::Complete,
    };
    let UploadDecision::Verified(bytes) = session.apply(access, action, |body| {
        assert_eq!(body, source);
        Inspection {
            format: SOURCE.file.format,
            digest: document_digest,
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
            digest: document_digest,
            ..SOURCE
        })
    });
    let DownloadDecision::Partial {
        tag,
        first,
        bytes: suffix,
        digest,
        ..
    } = response
    else {
        panic!("resumed read")
    };
    assert_eq!(first, Bytes(4));
    assert_eq!((tag, digest), (SOURCE.tag, document_digest));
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
