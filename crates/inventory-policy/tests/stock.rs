// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Exact stock permissions on a synthetic pair of lots and three locations.

#![cfg(test)]

mod common;

use std::io::{self, Write as _};

use common::{ACCESS, LINK};
use spwk_depot_inventory_policy::api::{
    Authority, Decision, Generation, OperationId, OperationKey, RecordId, StockAction, StockGrant,
};

const LOT: RecordId = RecordId(17);
const OTHER: RecordId = RecordId(18);
const BOX: RecordId = RecordId(101);
const WORKSHOP: RecordId = RecordId(102);
const SHELF: RecordId = RecordId(103);
const KEY: OperationKey = OperationKey {
    binding: LINK,
    generation: ACCESS.generation,
    operation: OperationId(17),
};

fn scopes() -> [StockGrant; 12] {
    let move_stock = |from, to| StockAction::Move { from, to };
    [
        StockGrant::new(LOT, move_stock(BOX, WORKSHOP)),
        StockGrant::new(LOT, move_stock(WORKSHOP, BOX)),
        StockGrant::new(LOT, move_stock(SHELF, WORKSHOP)),
        StockGrant::new(LOT, move_stock(BOX, SHELF)),
        StockGrant::new(OTHER, move_stock(BOX, WORKSHOP)),
        StockGrant::new(LOT, StockAction::Allocate(WORKSHOP)),
        StockGrant::new(LOT, StockAction::Allocate(SHELF)),
        StockGrant::new(OTHER, StockAction::Allocate(WORKSHOP)),
        StockGrant::new(LOT, StockAction::Split),
        StockGrant::new(OTHER, StockAction::Split),
        StockGrant::new(LOT, StockAction::Archive),
        StockGrant::new(OTHER, StockAction::Archive),
    ]
}

#[test]
fn stock_grants() -> io::Result<()> {
    let all = scopes();
    let single = |i: usize| all.get(i).map_or(&[][..], std::slice::from_ref);
    let mut trace = String::new();
    for (index, request) in all.iter().enumerate() {
        for member in 0..=all.len() {
            for installation in 0..=all.len() {
                let allowed = request.check(KEY, ACCESS, single(member), single(installation))
                    == Decision::Allow;
                assert_eq!(allowed, member == index && installation == index);
                trace.push(if allowed { 'A' } else { 'D' });
            }
        }
    }
    writeln!(io::stdout().lock(), "stock-grants-v1 {trace}")
}

#[test]
fn stock_permissions_cannot_survive_revocation_or_restore() {
    let all = scopes();
    for requested in all {
        assert_eq!(requested.check(KEY, ACCESS, &all, &all), Decision::Allow);
        for current in [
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
            Authority {
                generation: Generation(7),
                ..ACCESS
            },
        ] {
            assert_eq!(requested.check(KEY, current, &all, &all), Decision::Deny);
        }
    }
}

#[test]
fn separate_paths_cannot_be_combined_to_move_between_unapproved_places() {
    let all = scopes();
    for (index, request) in all.iter().enumerate() {
        let other: Vec<_> = all
            .iter()
            .enumerate()
            .filter_map(|(i, grant)| (i != index).then_some(*grant))
            .collect();
        for (member, installation) in [(&all[..], &other[..]), (&other[..], &all[..])] {
            assert_eq!(
                request.check(KEY, ACCESS, member, installation),
                Decision::Deny
            );
        }
    }
}
