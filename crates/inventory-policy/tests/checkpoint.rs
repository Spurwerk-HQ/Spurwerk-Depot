// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T09 progress through a synthetic snapshot and subsequent change pages.

#![cfg(test)]

mod common;
#[path = "checkpoint/query.rs"]
mod query;
#[path = "checkpoint/recovery.rs"]
mod recovery;

use core::num::NonZeroUsize;

use common::{ACCESS, LINK};
use spwk_depot_inventory_policy::api::{
    Authority, Checkpoint, Cursor, Decision, Durability, FilterId, Generation, Page, Position,
    Progress, SnapshotId, Traversal,
};

const FILTER: FilterId = FilterId(1);
const SNAPSHOT: SnapshotId = SnapshotId(2);
const BASE: Cursor = Cursor(30);
const NEXT: Cursor = Cursor(31);
const LATEST: Cursor = Cursor(32);

const THREE_PAGES: usize = 3;

fn start() -> Traversal {
    Traversal::start(
        LINK,
        ACCESS.generation,
        FILTER,
        SNAPSHOT,
        NonZeroUsize::new(THREE_PAGES).expect("positive page count"),
    )
}

fn saved(next: Option<Cursor>, changes_after: Cursor) -> Page {
    Page::Received {
        next,
        changes_after,
        durability: Durability::Saved,
    }
}

fn advance(current: &mut Traversal, page: Page) -> Checkpoint {
    let Progress::Advance(next) = current.review(ACCESS, current.checkpoint(), page) else {
        panic!("expected progress from {current:?} for {page:?}");
    };
    assert_eq!(current.checkpoint(), next);
    next
}

#[test]
fn the_last_snapshot_page_unlocks_changes_from_the_original_watermark() {
    let mut current = start();
    assert_eq!(current.checkpoint().position(), Position::Start);
    let second = advance(&mut current, saved(Some(NEXT), BASE));
    assert_eq!(
        second.position(),
        Position::Snapshot {
            next: NEXT,
            watermark: BASE
        }
    );
    for next in [None, Some(LATEST)] {
        assert_eq!(
            current.review(ACCESS, second, saved(next, LATEST)),
            Progress::Reject
        );
    }
    advance(&mut current, saved(Some(LATEST), BASE));
    let changes = advance(&mut current, saved(None, BASE));
    assert_eq!(changes.position(), Position::Changes(BASE));
    let more = advance(&mut current, saved(Some(NEXT), LATEST));
    assert_eq!(more.position(), Position::Changes(NEXT));
    let end = advance(&mut current, saved(None, LATEST));
    assert_eq!(end.position(), Position::Changes(LATEST));
}

#[test]
fn a_crash_only_replays_the_page_without_durable_progress() {
    let mut current = start();
    let mut conflicts = start();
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
        let request = current.checkpoint();
        assert_eq!(
            current.review(ACCESS, request, page(Durability::Pending)),
            Progress::Hold
        );
        assert_eq!(current.checkpoint(), request);
        let committed = advance(&mut current, Page::Resume(Durability::Saved));
        assert_eq!(
            advance(&mut conflicts, page(Durability::ConflictRecorded)),
            committed
        );
        assert_eq!(
            current.review(ACCESS, request, page(Durability::Saved)),
            Progress::Reject,
            "late response at {request:?}"
        );
    }
}

#[test]
fn a_page_cannot_migrate_to_another_subscription() {
    let max = NonZeroUsize::MIN;
    let other_grant = common::other_grant();
    for request in [
        Traversal::start(other_grant, ACCESS.generation, FILTER, SNAPSHOT, max),
        Traversal::start(LINK, Generation(7), FILTER, SNAPSHOT, max),
        Traversal::start(LINK, ACCESS.generation, FilterId(2), SNAPSHOT, max),
        Traversal::start(LINK, ACCESS.generation, FILTER, SnapshotId(3), max),
    ] {
        for page in [Page::Expired, saved(None, BASE)] {
            assert_eq!(
                start().review(ACCESS, request.checkpoint(), page),
                Progress::Reject
            );
        }
    }
}

#[test]
fn expiry_restore_and_revocation_require_different_recovery() {
    let mut snapshot = start();
    advance(&mut snapshot, saved(Some(NEXT), BASE));
    let mut changes = start();
    advance(&mut changes, saved(None, BASE));
    for mut current in [snapshot, changes] {
        let request = current.checkpoint();
        assert_eq!(
            current.review(ACCESS, request, Page::Expired),
            Progress::Restart
        );
        for page in [Page::Expired, saved(None, BASE)] {
            let restored = Authority {
                generation: Generation(7),
                ..ACCESS
            };
            assert_eq!(current.review(restored, request, page), Progress::Reconcile);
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
                assert_eq!(current.review(denied, request, page), Progress::Denied);
            }
        }
        assert_eq!(request, current.checkpoint());
    }
}

#[test]
fn a_continuation_cannot_cycle_through_an_intermediate_page() {
    let snapshot = start();
    let mut changes = start();
    advance(&mut changes, saved(None, BASE));
    for mut current in [snapshot, changes] {
        let first = advance(&mut current, saved(Some(NEXT), BASE));
        assert_eq!(
            current.review(ACCESS, first, saved(Some(NEXT), BASE)),
            Progress::Reject,
            "immediate cycle"
        );
        let second = advance(&mut current, saved(Some(LATEST), BASE));
        assert_eq!(
            current.review(ACCESS, second, saved(Some(NEXT), BASE)),
            Progress::Reject,
            "cycle through an earlier page"
        );
        assert_eq!(current.checkpoint(), second);
        advance(&mut current, saved(None, BASE));
    }
}

#[test]
fn a_late_reply_cannot_expire_a_new_read_after_an_idle_refresh() {
    let mut current = start();
    let initial = advance(&mut current, saved(None, BASE));
    let refreshed = advance(&mut current, saved(None, BASE));
    assert_eq!(refreshed.position(), initial.position());
    for page in [
        Page::Expired,
        saved(Some(NEXT), LATEST),
        saved(None, LATEST),
    ] {
        assert_eq!(current.review(ACCESS, initial, page), Progress::Reject);
        assert_eq!(current.checkpoint(), refreshed);
    }
}

#[test]
fn the_budget_includes_the_final_page_and_resets_only_at_a_batch_boundary() {
    let mut current = start();
    for _ in 0..=THREE_PAGES {
        let initial = current.checkpoint();
        let pending = Page::Received {
            next: Some(NEXT),
            changes_after: BASE,
            durability: Durability::Pending,
        };
        assert_eq!(current.review(ACCESS, initial, pending), Progress::Hold);
        for _ in 0..=THREE_PAGES {
            assert_eq!(
                current.review(ACCESS, initial, Page::Resume(Durability::Pending)),
                Progress::Hold
            );
        }
        advance(&mut current, Page::Resume(Durability::Saved));
        advance(&mut current, saved(Some(LATEST), BASE));
        let last = current.checkpoint();
        assert_eq!(
            current.review(ACCESS, last, saved(Some(Cursor(33)), BASE)),
            Progress::Limit
        );
        assert_eq!(current.checkpoint(), last);
        advance(&mut current, saved(None, BASE));
    }
}

#[test]
fn the_first_change_cursor_counts_even_before_any_continuation() {
    let mut current = start();
    advance(&mut current, saved(None, BASE));
    let second = advance(&mut current, saved(Some(NEXT), LATEST));
    assert_eq!(
        current.review(ACCESS, second, saved(Some(BASE), LATEST)),
        Progress::Reject
    );
    assert_eq!(current.checkpoint(), second);
}

#[test]
fn a_single_page_budget_still_allows_snapshot_handover_and_idle_reads() {
    let mut current =
        Traversal::start(LINK, ACCESS.generation, FILTER, SNAPSHOT, NonZeroUsize::MIN);
    for _ in 0..=THREE_PAGES {
        let request = current.checkpoint();
        assert_eq!(
            current.review(ACCESS, request, saved(Some(NEXT), BASE)),
            Progress::Limit
        );
        assert_eq!(current.checkpoint(), request);
        assert_eq!(
            advance(&mut current, saved(None, BASE)).position(),
            Position::Changes(BASE)
        );
    }
}

const FORWARD: Cursor = Cursor(33);
const UPDATED: Cursor = Cursor(34);

#[derive(Clone, Copy)]
enum Batch {
    Snapshot,
    Changes,
}

fn third_page(batch: Batch, filter: FilterId, limit: usize) -> (Traversal, Checkpoint) {
    let budget = NonZeroUsize::new(limit).expect("positive trial budget");
    let mut traversal = Traversal::start(LINK, ACCESS.generation, filter, SNAPSHOT, budget);
    if matches!(batch, Batch::Changes) {
        advance(&mut traversal, saved(None, BASE));
    }
    let previous = advance(&mut traversal, saved(Some(NEXT), BASE));
    advance(&mut traversal, saved(Some(LATEST), BASE));
    (traversal, previous)
}

fn page_marker(
    traversal: &mut Traversal,
    authority: Authority,
    request: Checkpoint,
    page: Page,
) -> char {
    let before = traversal.checkpoint();
    let result = traversal.review(authority, request, page);
    if !matches!(result, Progress::Advance(_)) {
        assert_eq!(traversal.checkpoint(), before);
    }
    match result {
        Progress::Advance(after) => {
            assert_eq!(traversal.checkpoint(), after);
            assert_ne!(before, after);
            match after.position() {
                Position::Changes(BASE) => 'B',
                Position::Changes(UPDATED) => 'Z',
                Position::Changes(FORWARD) => 'C',
                Position::Snapshot {
                    next: FORWARD,
                    watermark: BASE,
                } => 'N',
                Position::Start | Position::Changes(_) | Position::Snapshot { .. } => {
                    panic!("unexpected handover {after:?}")
                }
                _ => panic!("unknown position"),
            }
        }
        Progress::Restart => 'X',
        Progress::Denied => 'D',
        Progress::Reconcile => 'G',
        Progress::Hold => 'H',
        Progress::Limit => 'L',
        Progress::Reject => 'R',
        _ => panic!("unknown progress"),
    }
}

#[test]
fn page_matrix() -> std::io::Result<()> {
    use std::io::Write as _;

    let replies = [
        Page::Expired,
        Page::Received {
            next: None,
            changes_after: BASE,
            durability: Durability::Pending,
        },
        saved(None, BASE),
        Page::Received {
            next: None,
            changes_after: UPDATED,
            durability: Durability::ConflictRecorded,
        },
        saved(Some(FORWARD), BASE),
        saved(Some(FORWARD), UPDATED),
        saved(Some(LATEST), BASE),
        saved(Some(NEXT), BASE),
    ];
    let withdrawn = Authority {
        installation: Decision::Deny,
        ..ACCESS
    };
    let restored = Authority {
        generation: Generation(7),
        ..ACCESS
    };
    let mut markers = String::new();
    for (batch, budget, expected) in [
        (Batch::Snapshot, THREE_PAGES + 1, "XHBRNRRR"),
        (Batch::Snapshot, THREE_PAGES, "XHBRLRRR"),
        (Batch::Changes, THREE_PAGES + 1, "XHBZCCRR"),
        (Batch::Changes, THREE_PAGES, "XHBZLLRR"),
    ] {
        let (baseline, late) = third_page(batch, FILTER, budget);
        let current = baseline.checkpoint();
        let other = third_page(batch, FilterId(2), budget).0.checkpoint();
        for (access, request, want) in [
            (ACCESS, current, expected),
            (withdrawn, current, "DDDDDDDD"),
            (restored, current, "GGGGGGGG"),
            (ACCESS, late, "RRRRRRRR"),
            (ACCESS, other, "RRRRRRRR"),
        ] {
            for (page, target) in replies.into_iter().zip(want.chars()) {
                let (mut traversal, _) = third_page(batch, FILTER, budget);
                let actual = page_marker(&mut traversal, access, request, page);
                assert_eq!(actual, target, "case {}", markers.len() + 1);
                markers.push(actual);
            }
        }
    }
    assert_eq!(markers.len(), 160);
    writeln!(std::io::stdout().lock(), "pages-v1 {markers}")
}
