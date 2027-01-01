// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Remainders on complete snapshots in the private owner trial.

use super::{ACTOR, BOX_A, BOX_B, INVENTORY, TRACKS, pieces, tracks};
use spwk_depot_inventory_policy::api::{
    Inventory, InventoryId, LotQuantity, LotUnit, Member, PlacementError, PlacementRow,
    QuantityError, Role,
};

#[test]
fn the_remainder_survives_previews_and_confirmed_transfers() {
    let owner = Inventory::new_with_private_owner(INVENTORY, ACTOR);
    let lot = tracks(pieces(20));
    for left in 0..=20 {
        for right in 0..=20 - left {
            let rows: Vec<_> = [(BOX_A, left), (BOX_B, right)]
                .into_iter()
                .filter(|&(_, count)| count > 0)
                .map(|(slot, count)| PlacementRow::new(TRACKS, slot, pieces(count)))
                .collect();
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
        let empty = lot.restore_placements(&[]).expect("no occupied places");
        assert_eq!(empty.owner_unassigned(&inventory, ACTOR), None);
    }
}
