// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Compare the original media declaration with the completed representation.

use spwk_depot_media_study::api::{
    DocumentCheck, FileCategory, FileFormat, FileGrants, FileTransfer, Inspection, UploadAccess,
    UploadDecision, UploadDeclaration, UploadId, UploadMedia, UploadOperation, UploadPost,
    UploadRefusal, UploadReplay, UploadSubmission, UploadVersion,
};

use super::{DOCUMENT, INSPECTED, PieceEnd};

const PHOTOS: &[(UploadMedia, FileFormat)] = &[
    (UploadMedia::Jpeg, FileFormat::Jpeg),
    (UploadMedia::Png, FileFormat::Png),
    (UploadMedia::WebP, FileFormat::WebP),
    (UploadMedia::Heic, FileFormat::Heic),
];
const DOCUMENTS: &[(UploadMedia, FileFormat)] = &[
    (UploadMedia::Pdf, FileFormat::Pdf(DocumentCheck::Clear)),
    (UploadMedia::Docx, FileFormat::Docx(DocumentCheck::Clear)),
    (UploadMedia::Xlsx, FileFormat::Xlsx(DocumentCheck::Clear)),
    (UploadMedia::Odt, FileFormat::Odt(DocumentCheck::Clear)),
    (UploadMedia::Ods, FileFormat::Ods(DocumentCheck::Clear)),
];
const BODY: &[u8] = b"abc";
const RESOURCE: UploadId = UploadId(9);

fn post(category: FileCategory, media: UploadMedia) -> UploadPost<'static> {
    UploadPost {
        operation: UploadOperation(1),
        declaration: UploadDeclaration {
            request: FileTransfer {
                category,
                ..DOCUMENT
            },
            media,
            length: super::size(BODY.len()),
            digest: INSPECTED.digest,
        },
        bytes: BODY,
        end: PieceEnd::Complete,
    }
}

fn authorised(request: &FileTransfer) -> UploadAccess<'_> {
    let transfers = std::slice::from_ref(request);
    UploadAccess {
        grants: FileGrants {
            member: transfers,
            pairing: transfers,
        },
        ..super::access()
    }
}

fn check_complete(post: UploadPost<'_>, evidence: Inspection, expected: &UploadDecision) {
    let auth = authorised(&post.declaration.request);
    let mut slot = None;
    let result = post
        .submit(auth, &mut slot, RESOURCE, |_| evidence)
        .unwrap();
    let UploadSubmission::First(decision) = result else {
        panic!("new operation")
    };
    assert_eq!(&decision, expected);
    assert_eq!(
        slot.is_some(),
        matches!(expected, UploadDecision::Verified(_))
    );
}

fn check_resumed(post: UploadPost<'_>, evidence: Inspection, expected: &UploadDecision) {
    let auth = authorised(&post.declaration.request);
    let mut slot = None;
    let (first, last) = BODY.split_at(1);
    let start = UploadPost {
        bytes: first,
        end: PieceEnd::Interrupted,
        ..post
    };
    let result = start
        .submit(auth, &mut slot, RESOURCE, |_| panic!("incomplete"))
        .unwrap();
    assert_eq!(
        result,
        UploadSubmission::First(UploadDecision::Pending(super::size(first.len())))
    );
    let mut record = slot.expect("resumable");
    let action = super::piece(first.len(), last, PieceEnd::Complete);
    assert_eq!(&record.apply(auth, action, |_| evidence), expected);
    if expected == &UploadDecision::Unsupported {
        assert_eq!(
            start.replay(|| auth, |_| Some(&record)),
            UploadReplay::Reconcile
        );
    }
}

fn check_formats(run: impl Fn(UploadPost<'_>, Inspection, &UploadDecision)) {
    for (category, formats) in [
        (FileCategory::Document, DOCUMENTS),
        (FileCategory::Photo, PHOTOS),
    ] {
        for &(declared, _) in formats {
            for &(actual, format) in formats {
                let expected = if declared == actual {
                    UploadDecision::Verified(BODY.to_vec())
                } else {
                    UploadDecision::Unsupported
                };
                run(
                    post(category, declared),
                    Inspection {
                        format,
                        ..INSPECTED
                    },
                    &expected,
                );
            }
        }
    }
}

#[test]
fn incompatible_media_never_announce_a_resource_or_disclose_the_error_without_access() {
    for (category, formats) in [
        (FileCategory::Photo, DOCUMENTS),
        (FileCategory::Document, PHOTOS),
    ] {
        for &(media, _) in formats {
            let post = post(category, media);
            let auth = authorised(&post.declaration.request);
            let mut denied = auth;
            denied.grants.pairing = &[];
            for (access, expected) in [
                (denied, UploadRefusal::Denied),
                (auth, UploadRefusal::Unsupported),
            ] {
                let mut slot = None;
                let result = post.submit_reporting(
                    access,
                    &mut slot,
                    RESOURCE,
                    Some(UploadVersion(11)),
                    |_| panic!("unexpected progress"),
                    |_| panic!("unexpected inspection"),
                );
                assert_eq!(result, Err(expected));
                assert!(slot.is_none());
            }
        }
    }
}

#[test]
fn the_complete_body_must_match_the_announced_format() {
    check_formats(check_complete);
}

#[test]
fn a_resumed_body_must_match_the_original_format() {
    check_formats(check_resumed);
}
