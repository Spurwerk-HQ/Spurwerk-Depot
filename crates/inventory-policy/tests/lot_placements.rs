// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T02 and T07 quantities of one stock lot in multiple boxes.

#![cfg(test)]

#[path = "lot_placements/preview.rs"]
mod preview;
#[path = "lot_placements/unassigned.rs"]
mod unassigned;

use spwk_depot_inventory_policy::api::{
    AccountId, ArticleId, Generation, InstanceId, Inventory, InventoryId, LotKey, LotQuantity,
    LotUnit, Member, OriginId, PlacementError, PlacementRow, QuantityError, RecordId, Role, SlotId,
    StockLot,
};

const INVENTORY: InventoryId = InventoryId(1);
const ACTOR: AccountId = AccountId(11);
const BOX_A: SlotId = SlotId(5);
const BOX_B: SlotId = SlotId(6);
const PURCHASE: OriginId = OriginId(17);

const TRACKS: LotKey = LotKey {
    instance: InstanceId(5),
    generation: Generation(8),
    inventory: INVENTORY,
    article: ArticleId(23),
    lot: RecordId(67),
};
fn tracks(quantity: LotQuantity) -> StockLot {
    StockLot::new(TRACKS, PURCHASE, quantity)
}

fn pieces(count: u64) -> LotQuantity {
    LotQuantity::new(LotUnit::Piece, count, 0).expect("piece count")
}

#[test]
fn twenty_tracks_in_two_boxes_keep_one_total_and_one_origin() {
    let inventory = Inventory::new_with_private_owner(INVENTORY, ACTOR);
    let lot = tracks(pieces(20));
    let mut places = lot.placed_at(BOX_A);
    for (count, left, right) in [(10, 10, 10), (3, 7, 13)] {
        places
            .move_quantity(&inventory, ACTOR, BOX_A, BOX_B, pieces(count))
            .expect("transfer");
        assert_eq!(
            places.stocktake(&inventory, ACTOR, BOX_A),
            Some(pieces(left))
        );
        assert_eq!(
            places.stocktake(&inventory, ACTOR, BOX_B),
            Some(pieces(right))
        );
        assert_eq!(lot.balance(), pieces(left + right));
        assert_eq!(lot.origin_balance(PURCHASE), pieces(20));
    }
    assert_eq!(
        places.move_quantity(&inventory, ACTOR, BOX_A, BOX_B, pieces(8)),
        Err(PlacementError::Quantity(QuantityError::Insufficient)),
    );
    assert_eq!(places.stocktake(&inventory, ACTOR, BOX_A), Some(pieces(7)));
    assert_eq!(places.stocktake(&inventory, ACTOR, BOX_B), Some(pieces(13)));
    let count = |slot| {
        places
            .stocktake(&inventory, ACTOR, slot)
            .expect("owner")
            .digits()
    };
    let rest = places.owner_unassigned(&inventory, ACTOR).expect("owner");
    let snapshot = format!(
        "{}|{}|{}|{}\n",
        lot.balance().digits(),
        count(BOX_A),
        count(BOX_B),
        rest.digits()
    );
    assert_eq!(snapshot, include_str!("lot_placements/readback.txt"));
}

#[test]
fn restored_balances_are_independent_of_row_order() {
    let inventory = Inventory::new_with_private_owner(INVENTORY, ACTOR);
    let lot = tracks(pieces(20));
    for left in 1..20 {
        for right in 1..=20 - left {
            let first = PlacementRow::new(TRACKS, BOX_A, pieces(left));
            let second = PlacementRow::new(TRACKS, BOX_B, pieces(right));
            for rows in [[first, second], [second, first]] {
                let mut places = lot.restore_placements(&rows).expect("within the lot");
                assert_eq!(
                    places.stocktake(&inventory, ACTOR, BOX_A),
                    Some(pieces(left))
                );
                assert_eq!(
                    places.stocktake(&inventory, ACTOR, BOX_B),
                    Some(pieces(right))
                );
                places
                    .move_quantity(&inventory, ACTOR, BOX_B, BOX_A, pieces(right))
                    .expect("gather placed tracks");
                assert_eq!(
                    places.stocktake(&inventory, ACTOR, BOX_A),
                    Some(pieces(left + right))
                );
                assert_eq!(places.stocktake(&inventory, ACTOR, BOX_B), Some(pieces(0)));
                assert_eq!(
                    places.move_quantity(&inventory, ACTOR, BOX_A, BOX_B, pieces(left + right + 1)),
                    Err(PlacementError::Quantity(QuantityError::Insufficient))
                );
            }
        }
    }
    assert_eq!(lot.origin_balance(PURCHASE), pieces(20));
    assert_eq!(
        lot.restore_placements(&[])
            .expect("unassigned")
            .stocktake(&inventory, ACTOR, BOX_A),
        Some(pieces(0))
    );
}

#[test]
fn recovery_rejects_mixed_snapshots_even_with_the_same_place_numbers() {
    let lot = tracks(pieces(20));
    for foreign in [
        LotKey {
            instance: InstanceId(6),
            ..TRACKS
        },
        LotKey {
            generation: Generation(9),
            ..TRACKS
        },
        LotKey {
            inventory: InventoryId(2),
            ..TRACKS
        },
        LotKey {
            article: ArticleId(24),
            ..TRACKS
        },
        LotKey {
            lot: RecordId(68),
            ..TRACKS
        },
    ] {
        let rows = [
            PlacementRow::new(TRACKS, BOX_A, pieces(7)),
            PlacementRow::new(foreign, BOX_B, pieces(13)),
        ];
        assert_eq!(
            lot.restore_placements(&rows).unwrap_err(),
            PlacementError::Unavailable
        );
    }
}

#[test]
fn restored_lengths_retain_trailing_zeroes_and_the_stocktake_scope() {
    let owner = Inventory::new_with_private_owner(INVENTORY, ACTOR);
    let foreign = Inventory::new_with_private_owner(InventoryId(2), ACTOR);
    let metre = |digits| LotQuantity::new(LotUnit::Metre, digits, 3).expect("metres");
    let lot = tracks(metre(750));
    let balances = [
        PlacementRow::new(TRACKS, BOX_A, metre(500)),
        PlacementRow::new(TRACKS, BOX_B, metre(250)),
    ];
    let mut places = lot.restore_placements(&balances).expect("measured stock");
    assert_eq!(places.stocktake(&foreign, ACTOR, BOX_A), None);
    assert_eq!(
        places.move_quantity(&foreign, ACTOR, BOX_A, BOX_B, metre(500)),
        Err(PlacementError::Unavailable)
    );
    assert_eq!(places.stocktake(&owner, ACTOR, BOX_A), Some(metre(500)));
    assert_eq!(places.stocktake(&owner, ACTOR, BOX_B), Some(metre(250)));
}

#[test]
fn invalid_balances_cannot_be_restored() {
    let lot = tracks(pieces(20));
    let first = PlacementRow::new(TRACKS, BOX_A, pieces(7));
    let second = |count| PlacementRow::new(TRACKS, BOX_B, pieces(count));
    for (row, error) in [
        (first, PlacementError::DuplicatePlace),
        (
            second(0),
            PlacementError::Quantity(QuantityError::ZeroMovement),
        ),
        (
            second(14),
            PlacementError::Quantity(QuantityError::Insufficient),
        ),
    ] {
        assert_eq!(lot.restore_placements(&[first, row]).unwrap_err(), error);
    }
    let measured = tracks(LotQuantity::new(LotUnit::Metre, 750, 3).expect("metres"));
    for quantity in [
        pieces(1),
        LotQuantity::new(LotUnit::Millimetre, 500, 0).expect("mm"),
        LotQuantity::new(LotUnit::Metre, 50, 2).expect("different scale"),
    ] {
        let row = PlacementRow::new(TRACKS, BOX_A, quantity);
        assert_eq!(
            measured.restore_placements(&[row]).unwrap_err(),
            PlacementError::Representation
        );
    }
}

#[test]
fn every_split_and_full_return_preserve_the_lot() {
    let inventory = Inventory::new_with_private_owner(INVENTORY, ACTOR);
    for total in 1..=20 {
        let lot = tracks(pieces(total));
        let mut places = lot.placed_at(BOX_A);
        for amount in 1..=total {
            places
                .move_quantity(&inventory, ACTOR, BOX_A, BOX_B, pieces(amount))
                .expect("split");
            assert_eq!(
                places.stocktake(&inventory, ACTOR, BOX_A),
                Some(pieces(total - amount))
            );
            assert_eq!(
                places.stocktake(&inventory, ACTOR, BOX_B),
                Some(pieces(amount))
            );
            places
                .move_quantity(&inventory, ACTOR, BOX_B, BOX_A, pieces(amount))
                .expect("return");
            assert_eq!(
                places.stocktake(&inventory, ACTOR, BOX_A),
                Some(pieces(total))
            );
            assert_eq!(places.stocktake(&inventory, ACTOR, BOX_B), Some(pieces(0)));
        }
    }
}

#[test]
fn stocktake_and_move_require_their_own_assignments() {
    let lot = tracks(pieces(20));
    let mut places = lot.placed_at(BOX_A);
    let members = [Member {
        account: ACTOR,
        role: Role::Storekeeper,
        articles: &[],
        assigned_slots: &[BOX_A],
        stocktake_grants: &[],
        movement_grants: &[],
        exact_locations: &[],
        movement_histories: &[],
    }];
    let assigned = Inventory::new(INVENTORY, &members);
    let foreign = Inventory::new_with_private_owner(InventoryId(2), ACTOR);
    for inventory in [&assigned, &foreign] {
        assert_eq!(places.stocktake(inventory, ACTOR, BOX_B), None);
        for (from, to) in [(BOX_A, BOX_B), (BOX_B, BOX_A)] {
            assert_eq!(
                places.move_quantity(inventory, ACTOR, from, to, pieces(1)),
                Err(PlacementError::Unavailable),
            );
        }
    }
    assert_eq!(places.stocktake(&foreign, ACTOR, BOX_A), None);
    assert_eq!(places.stocktake(&assigned, ACTOR, BOX_A), Some(pieces(20)));
}

#[test]
fn an_editor_needs_separate_stocktake_and_movement_grants() {
    let lot = tracks(pieces(20));
    let mut places = lot.placed_at(BOX_A);
    let locations = &[BOX_A, BOX_B];
    let mover = AccountId(2);
    let counter = AccountId(3);
    let editor = Member {
        account: mover,
        role: Role::Editor,
        articles: &[],
        assigned_slots: locations,
        stocktake_grants: &[],
        movement_grants: locations,
        exact_locations: &[],
        movement_histories: &[],
    };
    let members = [
        Member {
            account: counter,
            stocktake_grants: locations,
            movement_grants: &[],
            ..editor
        },
        editor,
    ];
    let inventory = Inventory::new(INVENTORY, &members);
    places
        .move_quantity(&inventory, mover, BOX_A, BOX_B, pieces(10))
        .expect("allowed");
    assert_eq!(places.stocktake(&inventory, mover, BOX_B), None);
    assert_eq!(
        places.move_quantity(&inventory, counter, BOX_A, BOX_B, pieces(10)),
        Err(PlacementError::Unavailable)
    );
    assert_eq!(
        places.stocktake(&inventory, counter, BOX_B),
        Some(pieces(10))
    );
}

#[test]
fn only_exact_positive_movements_between_distinct_places_are_valid() {
    let inventory = Inventory::new_with_private_owner(INVENTORY, ACTOR);
    let metre = |digits| LotQuantity::new(LotUnit::Metre, digits, 3).expect("metres");
    let mm = |digits, scale| LotQuantity::new(LotUnit::Millimetre, digits, scale).expect("mm");
    let lot = tracks(metre(1250));
    let mut places = lot.placed_at(BOX_A);
    for (amount, error) in [
        (mm(1, 3), QuantityError::Inexact),
        (mm(0, 0), QuantityError::ZeroMovement),
        (pieces(1), QuantityError::Unit),
    ] {
        assert_eq!(
            places.move_quantity(&inventory, ACTOR, BOX_A, BOX_B, amount),
            Err(PlacementError::Quantity(error))
        );
    }
    assert_eq!(
        places.move_quantity(&inventory, ACTOR, BOX_A, BOX_A, mm(1, 0)),
        Err(PlacementError::SamePlace)
    );
    places
        .move_quantity(&inventory, ACTOR, BOX_A, BOX_B, mm(500, 0))
        .expect("exact split");
    assert_eq!(places.stocktake(&inventory, ACTOR, BOX_A), Some(metre(750)));
    assert_eq!(places.stocktake(&inventory, ACTOR, BOX_B), Some(metre(500)));
}
