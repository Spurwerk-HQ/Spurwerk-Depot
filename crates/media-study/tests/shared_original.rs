// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Shared drawing, overlapping backups and reclamation after the last detachment.

#![cfg(test)]

use core::time::Duration;

use spwk_depot_media_study::api::{
    AttachmentId, InventoryId, Reclamation, Recovery, Reference, SharedOriginal,
};

const DRAWING: &[u8] = b"synthetic drawing";
const FIRST: Reference = Reference {
    inventory: InventoryId(1),
    attachment: AttachmentId(10),
};
const SECOND: Reference = Reference {
    attachment: AttachmentId(11),
    ..FIRST
};
const OTHER: Reference = Reference {
    inventory: InventoryId(2),
    ..FIRST
};
const DETACHED: Duration = Duration::from_secs(8);
const INTERVAL: Duration = Duration::from_secs(5);
const DUE: Duration = Duration::from_secs(13);

fn drawing() -> SharedOriginal {
    SharedOriginal::new(FIRST, DRAWING.into()).expect("non-empty drawing")
}

#[test]
fn each_backup_restores_its_own_links_even_after_the_original_is_gone() {
    let mut original = drawing();
    assert!(original.attach(SECOND, DRAWING));
    let both = original.begin_backup().expect("two links");
    assert!(original.detach(FIRST, Duration::ZERO));
    assert_eq!(original.resolve(FIRST), None);
    assert_eq!(original.resolve(SECOND), Some(DRAWING));
    assert_eq!(
        original.reclaim(DUE, Some(INTERVAL), Recovery::Complete),
        Reclamation::Referenced
    );
    let second = original.begin_backup().expect("one link");
    assert!(original.detach(SECOND, DETACHED));
    assert!(original.begin_backup().is_none());
    assert_eq!(
        original.reclaim(DUE, Some(INTERVAL), Recovery::Complete),
        Reclamation::Held
    );

    let later = original
        .finish_backup(second, DRAWING.into())
        .expect("verified later copy");
    assert_eq!(
        original.reclaim(DUE, Some(INTERVAL), Recovery::Complete),
        Reclamation::Held
    );
    let earlier = original
        .finish_backup(both, DRAWING.into())
        .expect("verified earlier copy");
    assert_eq!(
        original.reclaim(DUE, Some(INTERVAL), Recovery::Complete),
        Reclamation::Reclaimed
    );
    drop(original);
    assert_eq!(earlier.resolve(FIRST), Some(DRAWING));
    assert_eq!(earlier.resolve(SECOND), Some(DRAWING));
    assert_eq!(later.resolve(FIRST), None);
    assert_eq!(later.resolve(SECOND), Some(DRAWING));
    assert_eq!(earlier.resolve(OTHER), None);
}

#[test]
fn only_the_last_detachment_starts_the_retention_interval() {
    let mut original = drawing();
    assert!(original.detach(FIRST, Duration::ZERO));
    assert!(original.attach(SECOND, DRAWING));
    assert_eq!(
        original.reclaim(DETACHED, Some(INTERVAL), Recovery::Complete),
        Reclamation::Referenced
    );
    assert!(original.detach(SECOND, DETACHED));
    assert!(!original.detach(SECOND, DUE));
    let before = DUE
        .checked_sub(Duration::from_nanos(1))
        .expect("fixture interval");
    for now in [Duration::ZERO, DETACHED, before] {
        assert_eq!(
            original.reclaim(now, Some(INTERVAL), Recovery::Complete),
            Reclamation::Retained
        );
    }
    assert_eq!(
        original.reclaim(DUE, None, Recovery::Complete),
        Reclamation::Retained
    );
    assert_eq!(
        original.reclaim(DUE, Some(INTERVAL), Recovery::Pending),
        Reclamation::Recovering
    );
    assert_eq!(
        original.reclaim(DUE, Some(INTERVAL), Recovery::Complete),
        Reclamation::Reclaimed
    );
    assert_eq!(
        original.reclaim(DUE, Some(INTERVAL), Recovery::Complete),
        Reclamation::Absent
    );
    assert!(!original.attach(FIRST, DRAWING));
    assert!(original.begin_backup().is_none());
}

#[test]
fn corrupt_copy_and_replayed_completion_cannot_drop_another_hold() {
    let mut original = drawing();
    let first = original.begin_backup().expect("first hold");
    let retry = original.begin_backup().expect("second hold");
    assert!(original.detach(FIRST, DETACHED));
    for wrong in [b"synthetic drawinG".as_slice(), b"synthetic", b""] {
        assert!(original.finish_backup(first, wrong.into()).is_none());
    }
    assert!(original.abort_backup(retry));
    assert!(!original.abort_backup(retry));
    assert!(original.finish_backup(retry, DRAWING.into()).is_none());
    assert_eq!(
        original.reclaim(DUE, Some(INTERVAL), Recovery::Complete),
        Reclamation::Held
    );
    assert!(original.finish_backup(first, DRAWING.into()).is_some());
    assert!(!original.abort_backup(first));
    assert_eq!(
        original.reclaim(DUE, Some(INTERVAL), Recovery::Complete),
        Reclamation::Reclaimed
    );
}

#[test]
fn equal_bytes_cannot_join_different_inventories_or_exchange_holds() {
    let mut original = drawing();
    let mut other = SharedOriginal::new(OTHER, DRAWING.into()).expect("second inventory");
    assert!(!original.attach(OTHER, DRAWING));
    assert!(!original.attach(SECOND, b"other drawing"));
    assert!(!original.detach(OTHER, DETACHED));
    assert_eq!(original.resolve(OTHER), None);
    assert_eq!(original.resolve(SECOND), None);
    let hold = original.begin_backup().expect("first inventory");
    let foreign = other.begin_backup().expect("second inventory");
    assert!(!original.abort_backup(foreign));
    assert!(other.finish_backup(hold, DRAWING.into()).is_none());
    assert!(original.abort_backup(hold));
    assert!(original.detach(FIRST, DETACHED));
    assert_eq!(
        original.reclaim(DUE, Some(INTERVAL), Recovery::Complete),
        Reclamation::Reclaimed
    );
    assert_eq!(other.resolve(OTHER), Some(DRAWING));
    assert!(other.finish_backup(foreign, DRAWING.into()).is_some());
}

#[test]
fn diagnostics_exclude_attachment_identifiers_and_contents() {
    let mut original = drawing();
    let hold = original.begin_backup().expect("backup");
    assert_eq!(format!("{original:?}"), "SharedOriginal { .. }");
    let copy = original.finish_backup(hold, DRAWING.into()).expect("copy");
    assert_eq!(format!("{copy:?}"), "OriginalSnapshot { .. }");
}

#[test]
fn releasing_or_replaying_a_hold_never_changes_the_live_links() {
    assert!(SharedOriginal::new(FIRST, Box::default()).is_none());
    let mut original = drawing();
    let saved = original.begin_backup().expect("first backup");
    assert!(!original.attach(FIRST, DRAWING));
    assert!(original.attach(SECOND, DRAWING));
    let before = original
        .finish_backup(saved, DRAWING.into())
        .expect("first copy");
    assert_eq!(before.resolve(SECOND), None);
    assert_eq!(original.resolve(SECOND), Some(DRAWING));

    let next = original.begin_backup().expect("later backup");
    assert!(!original.abort_backup(saved));
    assert!(original.finish_backup(saved, DRAWING.into()).is_none());
    assert!(original.detach(FIRST, DETACHED));
    assert!(original.detach(SECOND, DETACHED));
    assert_eq!(
        original.reclaim(Duration::MAX, Some(INTERVAL), Recovery::Complete),
        Reclamation::Held
    );
    assert!(original.abort_backup(next));
    assert_eq!(
        original.reclaim(Duration::MAX, Some(Duration::MAX), Recovery::Complete),
        Reclamation::Retained
    );
    assert_eq!(
        original.reclaim(Duration::MAX, Some(INTERVAL), Recovery::Complete),
        Reclamation::Reclaimed
    );
}
