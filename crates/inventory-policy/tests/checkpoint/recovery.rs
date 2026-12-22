// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T09 delayed pages after expiry, withdrawal or restore.

use std::io::{self, Write as _};

use spwk_depot_inventory_policy::api::{Authority, Decision, Durability, Generation, Page};

use super::{
    ACCESS, BASE, Batch, FILTER, FORWARD, THREE_PAGES, common, page_marker, saved, third_page,
};

fn scenarios() -> [(Authority, Page); 4] {
    let ready = saved(None, BASE);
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
        (ACCESS, Page::Expired),
        (member, ready),
        (installation, ready),
        (restored, ready),
    ]
}

#[test]
fn stopped_pages() -> io::Result<()> {
    let mut trace = String::new();
    for batch in [Batch::Snapshot, Batch::Changes] {
        for (access, trigger) in scenarios() {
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
        for (access, trigger) in scenarios() {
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
