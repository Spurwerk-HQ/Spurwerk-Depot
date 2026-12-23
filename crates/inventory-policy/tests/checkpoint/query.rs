// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Search and cursor choices across a snapshot and its first change request.

use core::num::NonZeroUsize;
use std::io::{self, Write as _};

use spwk_depot_inventory_policy::api::{
    Authority, Decision, FilterId, Generation, Page, PageAccess, PageEndpoint, Progress,
    SnapshotId, Traversal,
};

use super::{ACCESS, BASE, FILTER, LINK, NEXT, SNAPSHOT};

#[test]
fn page_queries() -> io::Result<()> {
    let mut reader = super::start();
    let boundary = "\u{1f682}".repeat(120);
    let combined = "a\u{0308}".repeat(60);
    let long_ascii = "a".repeat(121);
    let long_combined = format!("{combined}x");
    let terms = [
        None,
        Some(""),
        Some("a"),
        Some(boundary.as_str()),
        Some(long_ascii.as_str()),
        Some(combined.as_str()),
        Some(long_combined.as_str()),
    ];
    let mut trace = String::new();
    for preceding in [
        None,
        Some(super::saved(Some(NEXT), BASE)),
        Some(super::saved(None, BASE)),
    ] {
        if let Some(page) = preceding {
            super::advance(&mut reader, page);
        }
        let checkpoint = reader.checkpoint();
        for endpoint in [PageEndpoint::Records, PageEndpoint::Changes] {
            for search in terms {
                for cursor in [None, Some(NEXT), Some(BASE)] {
                    let access =
                        reader.authorise_query(ACCESS, checkpoint, endpoint, search, cursor);
                    assert!(
                        matches!(access, PageAccess::Allow | PageAccess::Reject),
                        "unexpected page decision: {access:?}"
                    );
                    trace.push(if access == PageAccess::Allow {
                        'A'
                    } else {
                        '-'
                    });
                }
            }
        }
    }
    assert_eq!(
        trace,
        concat!(
            "A-----A--A-----A-----",
            "---------------------",
            "-A-------------------",
            "---------------------",
            "---------------------",
            "--A------------------",
        )
    );
    writeln!(io::stdout().lock(), "page-queries-v1 {trace}")
}

#[test]
fn an_expired_snapshot_cannot_dispatch_its_last_cursor() {
    let mut reader = super::start();
    let request = super::advance(&mut reader, super::saved(Some(NEXT), BASE));
    assert_eq!(
        reader.review(ACCESS, request, Page::Expired),
        Progress::Restart
    );
    assert_eq!(
        reader.authorise_query(ACCESS, request, PageEndpoint::Records, None, Some(NEXT)),
        PageAccess::Reject
    );
}

#[test]
fn identical_markers_do_not_authorise_a_different_subscription_or_an_older_read() {
    let mut reader = super::start();
    let first = super::advance(&mut reader, super::saved(None, BASE));
    let current = super::advance(&mut reader, super::saved(None, BASE));
    let other = super::common::other_grant();
    for (binding, generation, filter, snapshot) in [
        (other, ACCESS.generation, FILTER, SNAPSHOT),
        (LINK, Generation(7), FILTER, SNAPSHOT),
        (LINK, ACCESS.generation, FilterId(2), SNAPSHOT),
        (LINK, ACCESS.generation, FILTER, SnapshotId(3)),
    ] {
        let mut foreign =
            Traversal::start(binding, generation, filter, snapshot, NonZeroUsize::MIN);
        let authority = Authority {
            binding,
            generation,
            ..ACCESS
        };
        for _ in 0..2 {
            assert!(matches!(
                foreign.review(authority, foreign.checkpoint(), super::saved(None, BASE)),
                Progress::Advance(_)
            ));
        }
        let request = foreign.checkpoint();
        assert_eq!(request.position(), current.position());
        assert_eq!(
            reader.authorise_query(ACCESS, request, PageEndpoint::Changes, None, Some(BASE)),
            PageAccess::Reject
        );
    }
    assert_eq!(
        reader.authorise_query(ACCESS, first, PageEndpoint::Changes, None, Some(BASE)),
        PageAccess::Reject
    );
    assert_eq!(
        reader.authorise_query(
            Authority {
                binding: other,
                ..ACCESS
            },
            current,
            PageEndpoint::Changes,
            None,
            Some(BASE)
        ),
        PageAccess::Denied
    );
    assert_eq!(
        reader.authorise_query(ACCESS, current, PageEndpoint::Changes, None, Some(BASE)),
        PageAccess::Allow
    );
    assert_eq!(reader.checkpoint(), current);
}

#[test]
fn withdrawal_or_restore_between_dispatch_and_reply_retires_the_read() {
    for (changed, decision, progress) in [
        (
            Authority {
                member: Decision::Deny,
                ..ACCESS
            },
            PageAccess::Denied,
            Progress::Denied,
        ),
        (
            Authority {
                installation: Decision::Deny,
                ..ACCESS
            },
            PageAccess::Denied,
            Progress::Denied,
        ),
        (
            Authority {
                generation: Generation(7),
                ..ACCESS
            },
            PageAccess::Reconcile,
            Progress::Reconcile,
        ),
    ] {
        for timing in [Timing::BeforeDispatch, Timing::BeforeReply] {
            let mut reader = super::start();
            let request = reader.checkpoint();
            let query = |reader: &mut Traversal, authority| {
                reader.authorise_query(authority, request, PageEndpoint::Records, Some("A"), None)
            };
            let reply = super::saved(None, BASE);
            match timing {
                Timing::BeforeDispatch => assert_eq!(query(&mut reader, changed), decision),
                Timing::BeforeReply => {
                    assert_eq!(query(&mut reader, ACCESS), PageAccess::Allow);
                    assert_eq!(reader.review(changed, request, reply), progress);
                }
            }
            assert_eq!(query(&mut reader, ACCESS), PageAccess::Reject);
            assert_eq!(reader.review(ACCESS, request, reply), Progress::Reject);
            assert_eq!(reader.checkpoint(), request);
        }
    }
}

enum Timing {
    BeforeDispatch,
    BeforeReply,
}
