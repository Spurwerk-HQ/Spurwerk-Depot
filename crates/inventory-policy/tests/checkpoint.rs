// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T09 progress through a synthetic snapshot and subsequent change pages.

#![cfg(test)]

mod common;

use common::{ACCESS, LINK};
use spwk_depot_inventory_policy::api::{
    Authority, Checkpoint, Cursor, Decision, Durability, FilterId, Generation, Page, Position,
    Progress, SnapshotId,
};

const FILTER: FilterId = FilterId(1);
const SNAPSHOT: SnapshotId = SnapshotId(2);
const BASE: Cursor = Cursor(30);
const NEXT: Cursor = Cursor(31);
const LATEST: Cursor = Cursor(32);

fn start() -> Checkpoint {
    Checkpoint::start(LINK, ACCESS.generation, FILTER, SNAPSHOT)
}

fn saved(next: Option<Cursor>, changes_after: Cursor) -> Page {
    Page::Received {
        next,
        changes_after,
        durability: Durability::Saved,
    }
}

fn advance(current: Checkpoint, page: Page) -> Checkpoint {
    let Progress::Advance(next) = current.review(ACCESS, current, page) else {
        panic!("expected progress from {current:?} for {page:?}");
    };
    next
}

#[test]
fn the_last_snapshot_page_unlocks_changes_from_the_original_watermark() {
    let initial = start();
    assert_eq!(initial.position(), Position::Start);
    let second = advance(initial, saved(Some(NEXT), BASE));
    assert_eq!(
        second.position(),
        Position::Snapshot {
            next: NEXT,
            watermark: BASE
        }
    );
    for next in [None, Some(LATEST)] {
        assert_eq!(
            second.review(ACCESS, second, saved(next, LATEST)),
            Progress::Reject
        );
    }
    let third = advance(second, saved(Some(LATEST), BASE));
    let changes = advance(third, saved(None, BASE));
    assert_eq!(changes.position(), Position::Changes(BASE));
    let more = advance(changes, saved(Some(NEXT), LATEST));
    assert_eq!(more.position(), Position::Changes(NEXT));
    let end = advance(more, saved(None, LATEST));
    assert_eq!(end.position(), Position::Changes(LATEST));
}

#[test]
fn a_crash_only_replays_the_page_without_durable_progress() {
    let mut current = start();
    for (next, changes_after) in [
        (Some(NEXT), BASE),
        (None, BASE),
        (Some(NEXT), LATEST),
        (None, LATEST),
    ] {
        let page = |durability| Page::Received {
            next,
            changes_after,
            durability,
        };
        assert_eq!(
            current.review(ACCESS, current, page(Durability::Pending)),
            Progress::Hold
        );
        let committed = advance(current, page(Durability::Saved));
        assert_eq!(
            advance(current, page(Durability::ConflictRecorded)),
            committed
        );
        assert_eq!(
            committed.review(ACCESS, current, page(Durability::Saved)),
            Progress::Reject,
            "late response at {current:?}"
        );
        current = committed;
    }
}

#[test]
fn a_page_cannot_migrate_to_another_subscription() {
    let other_grant = common::other_grant();
    for request in [
        Checkpoint::start(other_grant, ACCESS.generation, FILTER, SNAPSHOT),
        Checkpoint::start(LINK, Generation(7), FILTER, SNAPSHOT),
        Checkpoint::start(LINK, ACCESS.generation, FilterId(2), SNAPSHOT),
        Checkpoint::start(LINK, ACCESS.generation, FILTER, SnapshotId(3)),
    ] {
        for page in [Page::Expired, saved(None, BASE)] {
            assert_eq!(start().review(ACCESS, request, page), Progress::Reject);
        }
    }
}

#[test]
fn expiry_restore_and_revocation_require_different_recovery() {
    let snapshot = advance(start(), saved(Some(NEXT), BASE));
    let changes = advance(snapshot, saved(None, BASE));
    for current in [snapshot, changes] {
        assert_eq!(
            current.review(ACCESS, current, Page::Expired),
            Progress::Restart
        );
        for page in [Page::Expired, saved(None, BASE)] {
            let restored = Authority {
                generation: Generation(7),
                ..ACCESS
            };
            assert_eq!(current.review(restored, current, page), Progress::Reconcile);
            for denied in [
                Authority {
                    member: Decision::Deny,
                    ..ACCESS
                },
                Authority {
                    installation: Decision::Deny,
                    ..ACCESS
                },
                Authority {
                    binding: common::other_grant(),
                    ..ACCESS
                },
            ] {
                assert_eq!(current.review(denied, current, page), Progress::Denied);
            }
        }
    }
}

#[test]
fn a_continuation_cannot_request_the_same_page_again() {
    let snapshot = advance(start(), saved(Some(NEXT), BASE));
    let changes = advance(start(), saved(None, NEXT));
    for current in [snapshot, changes] {
        assert_eq!(
            current.review(ACCESS, current, saved(Some(NEXT), BASE)),
            Progress::Reject,
            "a self-referencing continuation would repeat {current:?}"
        );
    }
    assert_eq!(advance(changes, saved(None, NEXT)), changes, "idle refresh");
}
