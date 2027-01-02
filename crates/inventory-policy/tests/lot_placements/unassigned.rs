// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Remainders on complete snapshots in the private owner trial.

use super::{ACTOR, BOX_A, BOX_B, INVENTORY, PURCHASE, TRACKS, pieces, tracks};
use spwk_depot_inventory_policy::api::{
    Inventory, InventoryId, LotQuantity, LotUnit, Member, PlacementError, PlacementRow,
    QuantityError, RemainderMove, Role,
};

fn distribution(left: u64, right: u64) -> Vec<PlacementRow> {
    [(BOX_A, left), (BOX_B, right)]
        .into_iter()
        .filter(|&(_, count)| count > 0)
        .map(|(slot, count)| PlacementRow::new(TRACKS, slot, pieces(count)))
        .collect()
}

#[test]
fn the_remainder_survives_previews_and_confirmed_transfers() {
    let owner = Inventory::new_with_private_owner(INVENTORY, ACTOR);
    let lot = tracks(pieces(20));
    for left in 0..=20 {
        for right in 0..=20 - left {
            let rows = distribution(left, right);
            let rest = Some(pieces(20 - left - right));
            for (from, to, count) in [(BOX_A, BOX_B, left), (BOX_B, BOX_A, right)] {
                let mut places = lot.restore_placements(&rows).expect("within total");
                assert_eq!(places.owner_unassigned(&owner, ACTOR), rest);
                if count == 0 {
                    let error = PlacementError::Quantity(QuantityError::Insufficient);
                    assert_eq!(
                        places
                            .preview_move(&owner, ACTOR, from, to, pieces(1))
                            .unwrap_err(),
                        error
                    );
                    assert_eq!(
                        places.move_quantity(&owner, ACTOR, from, to, pieces(1)),
                        Err(error)
                    );
                    assert_eq!(places.stocktake(&owner, ACTOR, from), Some(pieces(0)));
                    assert_eq!(
                        places.stocktake(&owner, ACTOR, to),
                        Some(pieces(left + right))
                    );
                    assert_eq!(places.owner_unassigned(&owner, ACTOR), rest);
                    continue;
                }
                let preview = places
                    .preview_move(&owner, ACTOR, from, to, pieces(count))
                    .expect("preview");
                assert_eq!(preview.source_after, pieces(0));
                assert_eq!(preview.destination_after, pieces(left + right));
                assert_eq!(places.owner_unassigned(&owner, ACTOR), rest);
                places
                    .move_quantity(&owner, ACTOR, from, to, pieces(count))
                    .expect("move");
                assert_eq!(places.owner_unassigned(&owner, ACTOR), rest);
                assert_eq!(
                    places.stocktake(&owner, ACTOR, from),
                    Some(preview.source_after)
                );
                assert_eq!(
                    places.stocktake(&owner, ACTOR, to),
                    Some(preview.destination_after)
                );
            }
        }
    }
    assert_eq!(
        lot.placed_at(BOX_A).owner_unassigned(&owner, ACTOR),
        Some(pieces(0))
    );
}

#[test]
fn assignments_and_releases_preserve_prior_stock_for_every_partial_distribution() {
    let owner = Inventory::new_with_private_owner(INVENTORY, ACTOR);
    let lot = tracks(pieces(20));
    for left in 0..=20 {
        for right in 0..=20 - left {
            let rest = 20 - left - right;
            let mut places = lot
                .restore_placements(&distribution(left, right))
                .expect("within total");
            for (slot, held, other, untouched) in
                [(BOX_A, left, BOX_B, right), (BOX_B, right, BOX_A, left)]
            {
                for count in 1..=rest {
                    let amount = pieces(count);
                    let assign = RemainderMove::AssignTo(slot);
                    let release = RemainderMove::ReleaseFrom(slot);
                    let new_stock = pieces(held + count);
                    let remaining = pieces(rest - count);
                    let proposal = places
                        .preview_remainder(&owner, ACTOR, assign, amount)
                        .expect("assignable");
                    assert_eq!(proposal.source_after, remaining);
                    assert_eq!(proposal.destination_after, new_stock);
                    places
                        .move_remainder(&owner, ACTOR, assign, amount)
                        .expect("assignment");
                    assert_eq!(places.stocktake(&owner, ACTOR, slot), Some(new_stock));
                    assert_eq!(
                        places.stocktake(&owner, ACTOR, other),
                        Some(pieces(untouched))
                    );
                    assert_eq!(places.owner_unassigned(&owner, ACTOR), Some(remaining));
                    let reverse = places
                        .preview_remainder(&owner, ACTOR, release, amount)
                        .expect("releasable");
                    assert_eq!(reverse.source_after, pieces(held));
                    assert_eq!(reverse.destination_after, pieces(rest));
                    places
                        .move_remainder(&owner, ACTOR, release, amount)
                        .expect("release");
                    assert_eq!(places.stocktake(&owner, ACTOR, slot), Some(pieces(held)));
                    assert_eq!(
                        places.stocktake(&owner, ACTOR, other),
                        Some(pieces(untouched))
                    );
                    assert_eq!(places.owner_unassigned(&owner, ACTOR), Some(pieces(rest)));
                }
            }
        }
    }
}

#[test]
fn assign_twenty_tracks_then_release_three_for_a_lot_split() {
    let owner = Inventory::new_with_private_owner(INVENTORY, ACTOR);
    let lot = tracks(pieces(20));
    let mut places = lot.restore_placements(&[]).expect("entire lot unassigned");
    for (slot, remaining) in [(BOX_A, 10), (BOX_B, 0)] {
        let movement = RemainderMove::AssignTo(slot);
        let before = places.owner_unassigned(&owner, ACTOR);
        let preview = places
            .preview_remainder(&owner, ACTOR, movement, pieces(10))
            .expect("preview assignment");
        assert_eq!(preview.source_after, pieces(remaining));
        assert_eq!(preview.destination_after, pieces(10));
        assert_eq!(places.owner_unassigned(&owner, ACTOR), before);
        assert_eq!(places.stocktake(&owner, ACTOR, slot), Some(pieces(0)));
        places
            .move_remainder(&owner, ACTOR, movement, pieces(10))
            .expect("assign");
        assert_eq!(
            places.owner_unassigned(&owner, ACTOR),
            Some(preview.source_after)
        );
        assert_eq!(
            places.stocktake(&owner, ACTOR, slot),
            Some(preview.destination_after)
        );
    }
    let release = RemainderMove::ReleaseFrom(BOX_B);
    let preview = places
        .preview_remainder(&owner, ACTOR, release, pieces(3))
        .expect("preview release");
    assert_eq!(preview.source_after, pieces(7));
    assert_eq!(preview.destination_after, pieces(3));
    assert_eq!(places.owner_unassigned(&owner, ACTOR), Some(pieces(0)));
    places
        .move_remainder(&owner, ACTOR, release, pieces(3))
        .expect("release");
    assert_eq!(
        places.owner_unassigned(&owner, ACTOR),
        Some(preview.destination_after)
    );
    assert_eq!(
        places.stocktake(&owner, ACTOR, BOX_B),
        Some(preview.source_after)
    );
    assert_eq!(places.stocktake(&owner, ACTOR, BOX_A), Some(pieces(10)));
    assert_eq!(lot.balance(), pieces(20));
    assert_eq!(lot.origin_balance(PURCHASE), pieces(20));
}

#[test]
fn measured_remainder_keeps_the_original_precision() {
    let metres = |n| LotQuantity::new(LotUnit::Metre, n, 3).expect("metres");
    let lot = tracks(metres(1250));
    let places = lot
        .restore_placements(&[
            PlacementRow::new(TRACKS, BOX_A, metres(500)),
            PlacementRow::new(TRACKS, BOX_B, metres(250)),
        ])
        .expect("partial placement");
    let owner = Inventory::new_with_private_owner(INVENTORY, ACTOR);
    assert_eq!(places.owner_unassigned(&owner, ACTOR), Some(metres(500)));
}

#[test]
fn a_remainder_move_preserves_length_precision_or_changes_nothing() {
    let owner = Inventory::new_with_private_owner(INVENTORY, ACTOR);
    let metres = |n| LotQuantity::new(LotUnit::Metre, n, 3).expect("metres");
    let millimetres =
        |n, scale| LotQuantity::new(LotUnit::Millimetre, n, scale).expect("millimetres");
    let lot = tracks(metres(500));
    let mut places = lot.restore_placements(&[]).expect("no occupied places");
    let assign = RemainderMove::AssignTo(BOX_A);
    let release = RemainderMove::ReleaseFrom(BOX_A);
    places
        .move_remainder(&owner, ACTOR, assign, millimetres(250, 0))
        .expect("exact conversion");
    for movement in [assign, release] {
        for (amount, error) in [
            (metres(251), QuantityError::Insufficient),
            (metres(0), QuantityError::ZeroMovement),
            (pieces(1), QuantityError::Unit),
            (millimetres(1, 1), QuantityError::Inexact),
        ] {
            assert_eq!(
                places
                    .preview_remainder(&owner, ACTOR, movement, amount)
                    .unwrap_err(),
                PlacementError::Quantity(error)
            );
            assert_eq!(
                places.move_remainder(&owner, ACTOR, movement, amount),
                Err(PlacementError::Quantity(error))
            );
            assert_eq!(places.owner_unassigned(&owner, ACTOR), Some(metres(250)));
            assert_eq!(places.stocktake(&owner, ACTOR, BOX_A), Some(metres(250)));
        }
    }
    places
        .move_remainder(&owner, ACTOR, release, metres(250))
        .expect("release last length");
    assert_eq!(places.owner_unassigned(&owner, ACTOR), Some(metres(500)));
    assert_eq!(places.stocktake(&owner, ACTOR, BOX_A), Some(metres(0)));
}

#[test]
fn a_restricted_view_cannot_reveal_hidden_stock_by_subtraction() {
    let lot = tracks(pieces(20));
    let keeper = Member {
        account: ACTOR,
        role: Role::Storekeeper,
        articles: &[TRACKS.article],
        assigned_slots: &[BOX_A],
        exact_locations: &[BOX_A],
        movement_grants: &[],
        stocktake_grants: &[],
        movement_histories: &[],
    };
    let members = [keeper];
    let owner = Inventory::new_with_private_owner(INVENTORY, ACTOR);
    let duplicate = [
        Member {
            role: Role::Owner,
            ..keeper
        },
        keeper,
    ];
    for inventory in [
        Inventory::new(INVENTORY, &members),
        Inventory::new(INVENTORY, &[]),
        Inventory::new(INVENTORY, &duplicate),
        Inventory::new_with_private_owner(InventoryId(2), ACTOR),
    ] {
        for slot in [BOX_A, BOX_B] {
            let places = lot.placed_at(slot);
            assert_eq!(places.owner_unassigned(&inventory, ACTOR), None);
        }
        let row = PlacementRow::new(TRACKS, BOX_A, pieces(10));
        let mut places = lot.restore_placements(&[row]).expect("partial balances");
        for movement in [
            RemainderMove::AssignTo(BOX_A),
            RemainderMove::ReleaseFrom(BOX_A),
        ] {
            places
                .preview_remainder(&owner, ACTOR, movement, pieces(1))
                .expect("initially authorised");
            for amount in [pieces(1), pieces(11)] {
                assert_eq!(
                    places
                        .preview_remainder(&inventory, ACTOR, movement, amount)
                        .unwrap_err(),
                    PlacementError::Unavailable
                );
                assert_eq!(
                    places.move_remainder(&inventory, ACTOR, movement, amount),
                    Err(PlacementError::Unavailable)
                );
            }
            assert_eq!(places.stocktake(&owner, ACTOR, BOX_A), Some(pieces(10)));
            assert_eq!(places.owner_unassigned(&owner, ACTOR), Some(pieces(10)));
        }
        let empty = lot.restore_placements(&[]).expect("no occupied places");
        assert_eq!(empty.owner_unassigned(&inventory, ACTOR), None);
    }
}
