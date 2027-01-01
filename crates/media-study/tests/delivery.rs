// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Local website and API doubles for original retrieval.

use std::cell::Cell;

use spwk_depot_media_study::api::{
    self, Access, AttachmentId, Evidence, InventoryId, Original, Permission, Reference, Route,
};

const PHOTO: Reference = Reference {
    inventory: InventoryId(1),
    attachment: AttachmentId(10),
};
const OTHER: Reference = Reference {
    inventory: InventoryId(2),
    ..PHOTO
};
const COPY: Reference = Reference {
    attachment: AttachmentId(11),
    ..PHOTO
};
const UPLOAD: &[u8] = b"EXIF|pixels|tail";
const BOTH: [Route; 2] = [Route::Website, Route::PairedApi];
const INCOMPLETE: [&[Permission]; 3] = [&[Permission::Photo], &[Permission::Original], &[]];

struct Trial<'a> {
    member: &'a [Permission],
    pairing: &'a [Permission],
    record: Original<'a>,
    bytes: Evidence<'a>,
    reads: Cell<u32>,
}

fn trial() -> Trial<'static> {
    let rights = &[Permission::Photo, Permission::Original];
    Trial {
        member: rights,
        pairing: rights,
        record: Original {
            reference: PHOTO,
            required: &[Permission::Photo],
        },
        bytes: Evidence {
            reference: PHOTO,
            expected: UPLOAD,
            recovered: UPLOAD,
        },
        reads: Cell::new(0),
    }
}

impl Access for Trial<'_> {
    fn lookup(&self, reference: Reference) -> Option<Original<'_>> {
        (reference == self.record.reference).then_some(self.record)
    }

    fn member_allows(&self, reference: Reference, permission: Permission) -> bool {
        reference == PHOTO && self.member.contains(&permission)
    }

    fn pairing_allows(&self, reference: Reference, permission: Permission) -> bool {
        reference == PHOTO && self.pairing.contains(&permission)
    }

    fn read(&self, _reference: Reference) -> Option<Evidence<'_>> {
        self.reads.set(self.reads.get() + 1);
        Some(self.bytes)
    }
}

#[test]
fn diagnostic_output_omits_file_contents() {
    let store = trial();
    assert_eq!(
        format!("{:?}", store.bytes),
        format!("Evidence {{ reference: {:?}, .. }}", PHOTO)
    );
}

#[test]
fn the_same_original_is_returned_on_both_routes() {
    let store = trial();
    for route in BOTH {
        assert_eq!(api::retrieve(&store, route, PHOTO), Some(UPLOAD));
    }
    assert_eq!(store.reads.get(), 2);
}

#[test]
fn another_inventory_or_reference_cannot_reuse_a_grant_for_identical_bytes() {
    for reference in [OTHER, COPY] {
        let mut store = trial();
        store.record.reference = reference;
        store.bytes.reference = reference;
        for route in BOTH {
            assert_eq!(api::retrieve(&store, route, reference), None);
            assert_eq!(api::retrieve(&store, route, PHOTO), None);
        }
        assert_eq!(store.reads.get(), 0);
    }
}

#[test]
fn member_revocation_stops_both_routes_before_storage_access() {
    let mut store = trial();
    for route in BOTH {
        assert_eq!(api::retrieve(&store, route, PHOTO), Some(UPLOAD));
    }
    for rights in INCOMPLETE {
        store.member = rights;
        for route in BOTH {
            assert_eq!(api::retrieve(&store, route, PHOTO), None);
        }
    }
    assert_eq!(store.reads.get(), 2);
}

#[test]
fn a_pairing_can_only_narrow_access() {
    let mut store = trial();
    for rights in INCOMPLETE {
        store.pairing = rights;
        assert_eq!(api::retrieve(&store, Route::PairedApi, PHOTO), None);
        assert_eq!(store.reads.get(), 0);
    }
    assert_eq!(api::retrieve(&store, Route::Website, PHOTO), Some(UPLOAD));
}

#[test]
fn each_restricted_original_requires_its_own_grant() {
    for extra in [
        Permission::Receipt,
        Permission::WarrantyFile,
        Permission::Location,
    ] {
        let rights = [Permission::Original, Permission::Photo, extra];
        let required = [Permission::Photo, extra];
        let mut store = trial();
        store.record.required = &required;
        for route in BOTH {
            assert_eq!(api::retrieve(&store, route, PHOTO), None);
        }
        store.member = &rights;
        assert_eq!(api::retrieve(&store, Route::PairedApi, PHOTO), None);
        assert_eq!(store.reads.get(), 0);
        store.pairing = &rights;
        for route in BOTH {
            assert_eq!(api::retrieve(&store, route, PHOTO), Some(UPLOAD));
        }
    }
}

#[test]
fn missing_classification_substitution_and_corruption_withhold_bytes() {
    let mut store = trial();
    store.record.required = &[];
    assert_eq!(api::retrieve(&store, Route::Website, PHOTO), None);
    assert_eq!(store.reads.get(), 0);
    store.record.required = &[Permission::Photo];
    for route in BOTH {
        store.bytes.reference = COPY;
        assert_eq!(api::retrieve(&store, route, PHOTO), None);
        store.bytes.reference = PHOTO;
        let same_length = b"EXIF|pixEls|tail";
        assert_eq!(same_length.len(), UPLOAD.len());
        for changed in [&b"EXIF|pixels"[..], b"pixels|tail", b"", same_length] {
            store.bytes.recovered = changed;
            assert_eq!(api::retrieve(&store, route, PHOTO), None);
        }
        store.bytes.recovered = UPLOAD;
    }
}
