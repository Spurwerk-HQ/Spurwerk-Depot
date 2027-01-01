// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T09 held pages and delayed replies after expiry, withdrawal or restore.

use std::io::{self, Write as _};

use spwk_depot_inventory_policy::api::{
    Authority, Decision, Durability, Generation, Page, PageAccess, PageEndpoint, Progress,
};

use super::{
    ACCESS, BASE, Batch, FILTER, FORWARD, LATEST, THREE_PAGES, advance, common, page_marker, saved,
    third_page,
};

fn scenarios(ready: Page) -> [(Authority, Page, Progress); 4] {
    let member = Authority {
        member: Decision::Deny,
        ..ACCESS
    };
    let installation = Authority {
        installation: Decision::Deny,
        ..ACCESS
    };
    let restored = Authority {
        generation: Generation(7),
        ..ACCESS
    };
    [
        (ACCESS, Page::Expired, Progress::Restart),
        (member, ready, Progress::Denied),
        (installation, ready, Progress::Denied),
        (restored, ready, Progress::Reconcile),
    ]
}

const HELD: Page = Page::Received {
    next: Some(FORWARD),
    changes_after: BASE,
    durability: Durability::Pending,
};

#[test]
fn a_second_reply_cannot_replace_a_held_page() {
    for (batch, endpoint) in [
        (Batch::Snapshot, PageEndpoint::Records),
        (Batch::Changes, PageEndpoint::Changes),
    ] {
        for status in [Durability::Saved, Durability::ConflictRecorded] {
            let (mut reader, earlier) = third_page(batch, FILTER, THREE_PAGES + 1);
            let request = reader.checkpoint();
            let complete = Page::Resume(status);
            assert_eq!(reader.review(ACCESS, request, complete), Progress::Reject);
            assert_eq!(reader.review(ACCESS, request, HELD), Progress::Hold);
            assert_eq!(reader.review(ACCESS, earlier, complete), Progress::Reject);
            assert_eq!(
                reader.authorise_query(ACCESS, request, endpoint, None, Some(LATEST)),
                PageAccess::Reject
            );
            for replacement in [saved(None, BASE), saved(Some(FORWARD), BASE), HELD] {
                assert_eq!(
                    reader.review(ACCESS, request, replacement),
                    Progress::Reject
                );
                assert_eq!(reader.checkpoint(), request);
            }
            let (mut direct, _) = third_page(batch, FILTER, THREE_PAGES + 1);
            let expected = advance(&mut direct, saved(Some(FORWARD), BASE));
            assert_eq!(advance(&mut reader, complete), expected);
            assert_eq!(reader.review(ACCESS, expected, complete), Progress::Reject);
            advance(&mut reader, saved(None, BASE));
        }
    }
}

#[test]
fn a_stop_discards_the_held_reply_before_local_completion() {
    for batch in [Batch::Snapshot, Batch::Changes] {
        let complete = Page::Resume(Durability::Saved);
        for (access, input, expected) in scenarios(complete) {
            let (mut reader, _) = third_page(batch, FILTER, THREE_PAGES + 1);
            let dispatch = reader.checkpoint();
            assert_eq!(reader.review(ACCESS, dispatch, HELD), Progress::Hold);
            assert_eq!(reader.review(access, dispatch, input), expected);
            assert_eq!(reader.review(ACCESS, dispatch, complete), Progress::Reject);
            assert_eq!(reader.checkpoint(), dispatch);
        }
    }
}

#[test]
fn stopped_pages() -> io::Result<()> {
    let mut trace = String::new();
    for batch in [Batch::Snapshot, Batch::Changes] {
        for (access, trigger, _) in scenarios(saved(None, BASE)) {
            let (mut reader, _) = third_page(batch, FILTER, THREE_PAGES + 1);
            let dispatch = reader.checkpoint();
            trace.push(page_marker(&mut reader, access, dispatch, trigger));
            for late in [
                saved(None, BASE),
                saved(Some(FORWARD), BASE),
                Page::Received {
                    next: None,
                    changes_after: BASE,
                    durability: Durability::ConflictRecorded,
                },
                Page::Expired,
            ] {
                trace.push(page_marker(&mut reader, ACCESS, dispatch, late));
                assert_eq!(reader.checkpoint(), dispatch);
            }
        }
        let (mut reader, previous) = third_page(batch, FILTER, THREE_PAGES + 1);
        let dispatch = reader.checkpoint();
        let other = Authority {
            binding: common::other_grant(),
            ..ACCESS
        };
        trace.push(page_marker(&mut reader, other, dispatch, Page::Expired));
        for (access, trigger, _) in scenarios(saved(None, BASE)) {
            trace.push(page_marker(&mut reader, access, previous, trigger));
        }
        trace.push(page_marker(
            &mut reader,
            ACCESS,
            dispatch,
            saved(None, BASE),
        ));
    }
    assert_eq!(trace, "XRRRRDRRRRDRRRRGRRRRDRDDGB".repeat(2));
    writeln!(io::stdout().lock(), "stopped-pages-v1 {trace}")
}
