// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! MED-01, MED-04 and MED-06 per-record photograph checks.

#![cfg(test)]

use core::time::Duration;

use spwk_depot_media_study::api::{
    AttachmentId, InventoryId, PhotoError, PhotoRole, RecordPhotos, Reference, SharedOriginal,
};

const ITEM: Reference = Reference {
    inventory: InventoryId(1),
    attachment: AttachmentId(10),
};
const LABEL: Reference = Reference {
    attachment: AttachmentId(11),
    ..ITEM
};
const OTHER: Reference = Reference {
    inventory: InventoryId(2),
    ..ITEM
};

#[test]
fn shared_bytes_keep_independent_roles_when_the_label_is_detached() {
    let bytes = b"synthetic photo";
    let mut original = SharedOriginal::new(ITEM, bytes.as_slice().into())
        .expect("the synthetic original contains non-empty bytes");
    assert!(original.attach(LABEL, bytes));
    let mut photos = RecordPhotos::new(ITEM.inventory);
    assert_eq!(photos.attach(ITEM, PhotoRole::Item), Ok(()));
    assert_eq!(photos.select_cover(ITEM), Ok(()));
    assert_eq!(photos.attach(LABEL, PhotoRole::PackagingLabel), Ok(()));
    assert_eq!(photos.role(LABEL), Some(PhotoRole::PackagingLabel));
    assert_eq!(photos.role(ITEM), Some(PhotoRole::Item));
    assert_eq!(photos.detach(LABEL), Ok(()));
    assert!(original.detach(LABEL, Duration::ZERO));
    assert_eq!(photos.cover(), Some(ITEM));
    assert_eq!(photos.role(LABEL), None);
    assert_eq!(photos.role(ITEM), Some(PhotoRole::Item));
    assert_eq!(original.resolve(LABEL), None);
    assert_eq!(original.resolve(ITEM), Some(bytes.as_slice()));
}

#[test]
fn either_role_can_stand_alone_and_cover_selection_is_explicit() {
    for role in [PhotoRole::Item, PhotoRole::PackagingLabel] {
        let mut photos = RecordPhotos::new(ITEM.inventory);
        assert_eq!(photos.attach(ITEM, role), Ok(()));
        assert_eq!(photos.cover(), None);
        assert_eq!(photos.select_cover(ITEM), Ok(()));
        assert_eq!(photos.attach(LABEL, role), Ok(()));
        assert_eq!(photos.select_cover(LABEL), Ok(()));
        assert_eq!(photos.cover(), Some(LABEL));
        assert_eq!(photos.detach(LABEL), Ok(()));
        assert_eq!(photos.cover(), None);
        assert_eq!(photos.role(ITEM), Some(role));
        assert_eq!(photos.select_cover(LABEL), Err(PhotoError::Unavailable));
        assert_eq!(photos.detach(LABEL), Err(PhotoError::Unavailable));
    }
}

#[test]
fn a_duplicate_unknown_or_foreign_reference_cannot_change_a_record() {
    let mut photos = RecordPhotos::new(ITEM.inventory);
    assert_eq!(photos.attach(ITEM, PhotoRole::Item), Ok(()));
    assert_eq!(photos.select_cover(ITEM), Ok(()));
    assert_eq!(
        photos.attach(ITEM, PhotoRole::PackagingLabel),
        Err(PhotoError::AlreadyAttached)
    );
    assert_eq!(
        photos.attach(OTHER, PhotoRole::PackagingLabel),
        Err(PhotoError::Unavailable)
    );
    for absent in [LABEL, OTHER] {
        assert_eq!(photos.role(absent), None);
        assert_eq!(photos.select_cover(absent), Err(PhotoError::Unavailable));
        assert_eq!(photos.detach(absent), Err(PhotoError::Unavailable));
    }
    assert_eq!(photos.cover(), Some(ITEM));
    assert_eq!(photos.role(ITEM), Some(PhotoRole::Item));
}
