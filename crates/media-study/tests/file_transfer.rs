// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Offline decisions for classified attachments in the paired inventory.

use spwk_depot_media_study::api::{
    AttachmentId, Bytes, ClassifiedFile, Direction, DocumentCheck, FileCategory, FileFormat,
    FileGrants, FileTransfer, InventoryId, Reference, TransferDecision,
};

const ATTACHMENT: Reference = Reference {
    inventory: InventoryId(1),
    attachment: AttachmentId(10),
};
const OTHER_REFERENCES: [Reference; 2] = [
    Reference {
        inventory: InventoryId(2),
        ..ATTACHMENT
    },
    Reference {
        attachment: AttachmentId(11),
        ..ATTACHMENT
    },
];
const CATEGORIES: [FileCategory; 4] = [
    FileCategory::Photo,
    FileCategory::Document,
    FileCategory::Receipt,
    FileCategory::WarrantyFile,
];
const PHOTO_TRANSFERS: [FileTransfer; 2] = [
    transfer(FileCategory::Photo, Direction::Download),
    transfer(FileCategory::Photo, Direction::Upload),
];
const DOCUMENT_TRANSFERS: [FileTransfer; 4] = [
    transfer(FileCategory::Document, Direction::Download),
    transfer(FileCategory::Document, Direction::Upload),
    transfer(FileCategory::Receipt, Direction::Download),
    transfer(FileCategory::WarrantyFile, Direction::Download),
];

const fn transfer(category: FileCategory, direction: Direction) -> FileTransfer {
    FileTransfer {
        reference: ATTACHMENT,
        category,
        direction,
    }
}

fn documents(check: DocumentCheck) -> [FileFormat; 5] {
    [
        FileFormat::Pdf(check),
        FileFormat::Docx(check),
        FileFormat::Xlsx(check),
        FileFormat::Odt(check),
        FileFormat::Ods(check),
    ]
}

fn permitted_transfers() -> impl Iterator<Item = FileTransfer> {
    PHOTO_TRANSFERS.into_iter().chain(DOCUMENT_TRANSFERS)
}

fn sample(category: FileCategory) -> ClassifiedFile {
    let format = if category == FileCategory::Photo {
        FileFormat::Jpeg
    } else {
        FileFormat::Pdf(DocumentCheck::Clear)
    };
    ClassifiedFile {
        reference: ATTACHMENT,
        category,
        format,
        size: Bytes(1024),
    }
}

fn with_both_grants(request: FileTransfer, file: &ClassifiedFile) -> TransferDecision {
    FileGrants {
        member: &[request],
        pairing: &[request],
    }
    .check(request, file)
}

fn check_missing_grant(request: FileTransfer, incomplete: &[FileTransfer]) {
    let file = sample(request.category);
    for rights in [
        FileGrants {
            member: incomplete,
            pairing: &[request],
        },
        FileGrants {
            member: &[request],
            pairing: incomplete,
        },
    ] {
        assert_eq!(
            rights.check(request, &file),
            TransferDecision::Deny,
            "{request:?} {rights:?}"
        );
    }
}

#[test]
fn the_member_and_the_pairing_must_each_permit_the_transfer() {
    for request in permitted_transfers() {
        let file = sample(request.category);
        assert_eq!(with_both_grants(request, &file), TransferDecision::Allow);
        check_missing_grant(request, &[]);
        let opposite = match request.direction {
            Direction::Upload => Direction::Download,
            Direction::Download => Direction::Upload,
        };
        check_missing_grant(request, &[transfer(request.category, opposite)]);
    }
}

#[test]
fn a_grant_for_another_category_never_substitutes_for_the_requested_one() {
    for request in permitted_transfers() {
        for category in CATEGORIES {
            if category != request.category {
                check_missing_grant(request, &[transfer(category, request.direction)]);
            }
        }
    }
}

#[test]
fn the_classification_cannot_be_changed_by_a_request_or_its_grants() {
    for request in permitted_transfers() {
        for category in CATEGORIES {
            if category != request.category {
                let file = sample(category);
                assert_eq!(
                    with_both_grants(request, &file),
                    TransferDecision::Deny,
                    "{request:?} {category:?}"
                );
            }
        }
    }
}

#[test]
fn the_inventory_and_attachment_version_must_match_each_grant_and_the_classification() {
    for request in permitted_transfers() {
        for reference in OTHER_REFERENCES {
            check_missing_grant(
                request,
                &[FileTransfer {
                    reference,
                    ..request
                }],
            );
            let file = ClassifiedFile {
                reference,
                ..sample(request.category)
            };
            assert_eq!(
                with_both_grants(request, &file),
                TransferDecision::Deny,
                "{request:?} {reference:?}"
            );
        }
    }
}

#[test]
fn receipts_and_warranty_files_remain_download_only_even_with_upload_grants() {
    for category in [FileCategory::Receipt, FileCategory::WarrantyFile] {
        let file = sample(category);
        let upload = transfer(category, Direction::Upload);
        assert_eq!(with_both_grants(upload, &file), TransferDecision::Deny);
    }
}

fn check_format(request: FileTransfer, format: FileFormat, expected: TransferDecision) {
    let file = ClassifiedFile {
        format,
        ..sample(request.category)
    };
    assert_eq!(
        with_both_grants(request, &file),
        expected,
        "{request:?} {format:?}"
    );
}

#[test]
fn the_inspected_format_must_match_the_category() {
    let photos = [
        FileFormat::Jpeg,
        FileFormat::Png,
        FileFormat::WebP,
        FileFormat::Heic,
    ];
    for request in PHOTO_TRANSFERS {
        for format in photos {
            check_format(request, format, TransferDecision::Allow);
        }
        for format in documents(DocumentCheck::Clear) {
            check_format(request, format, TransferDecision::Unsupported);
        }
    }
    for request in DOCUMENT_TRANSFERS {
        for format in documents(DocumentCheck::Clear) {
            check_format(request, format, TransferDecision::Allow);
        }
        for format in photos {
            check_format(request, format, TransferDecision::Unsupported);
        }
    }
    for request in permitted_transfers() {
        check_format(request, FileFormat::Other, TransferDecision::Unsupported);
    }
}

#[test]
fn active_or_unverified_documents_are_refused() {
    for request in DOCUMENT_TRANSFERS {
        for check in [
            DocumentCheck::Macro,
            DocumentCheck::Script,
            DocumentCheck::Unverified,
        ] {
            for format in documents(check) {
                check_format(request, format, TransferDecision::Unsupported);
            }
        }
    }
}

#[test]
fn the_complete_file_must_be_nonempty_and_within_the_inclusive_limit() {
    for request in PHOTO_TRANSFERS {
        check_limit(request, FileFormat::Heic, 20_971_520);
    }
    for request in DOCUMENT_TRANSFERS {
        check_limit(request, FileFormat::Ods(DocumentCheck::Clear), 52_428_800);
    }
}

fn check_limit(request: FileTransfer, format: FileFormat, maximum: u64) {
    for (length, expected) in [
        (0, TransferDecision::InvalidSize),
        (1, TransferDecision::Allow),
        (maximum, TransferDecision::Allow),
        (maximum + 1, TransferDecision::InvalidSize),
    ] {
        let file = ClassifiedFile {
            reference: request.reference,
            category: request.category,
            format,
            size: Bytes(length),
        };
        assert_eq!(
            with_both_grants(request, &file),
            expected,
            "{request:?} {length}"
        );
    }
}
