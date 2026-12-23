// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Search and cursor choices across a snapshot and its first change request.

use std::io::{self, Write as _};

use spwk_depot_inventory_policy::api::PageEndpoint;

use super::{BASE, NEXT};

#[test]
fn page_queries() -> io::Result<()> {
    let mut reader = super::start();
    let initial = reader.checkpoint();
    let continuation = super::advance(&mut reader, super::saved(Some(NEXT), BASE));
    let changes = super::advance(&mut reader, super::saved(None, BASE));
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
    for checkpoint in [initial, continuation, changes] {
        for endpoint in [PageEndpoint::Records, PageEndpoint::Changes] {
            for search in terms {
                for cursor in [None, Some(NEXT), Some(BASE)] {
                    let allowed = checkpoint
                        .position()
                        .matches_query(endpoint, search, cursor);
                    trace.push(if allowed { 'A' } else { '-' });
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
