// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Non-mutating movement review with separate read and write scopes.

use super::{ACTOR, BOX_A, BOX_B, INVENTORY, TRACKS, pieces, tracks};
use spwk_depot_inventory_policy::api::{
    ArticleId, Inventory, InventoryId, Member, PlacementError, QuantityError, Role,
};

#[test]
fn preview_leaves_both_boxes_unchanged_until_a_fresh_check() {
    let owner = Inventory::new_with_private_owner(INVENTORY, ACTOR);
    let lot = tracks(pieces(20));
    let mut places = lot.placed_at(BOX_A);
    places
        .move_quantity(&owner, ACTOR, BOX_A, BOX_B, pieces(10))
        .expect("split");
    for (from, to) in [(BOX_A, BOX_B), (BOX_B, BOX_A)] {
        for amount in 1..=10 {
            let preview = places
                .preview_move(&owner, ACTOR, from, to, pieces(amount))
                .expect("preview");
            assert_eq!(preview.source_after, pieces(10 - amount));
            assert_eq!(preview.destination_after, pieces(10 + amount));
        }
    }
    assert_eq!(places.stocktake(&owner, ACTOR, BOX_A), Some(pieces(10)));
    assert_eq!(places.stocktake(&owner, ACTOR, BOX_B), Some(pieces(10)));
    let revoked = Inventory::new(INVENTORY, &[]);
    let foreign = Inventory::new_with_private_owner(InventoryId(2), ACTOR);
    for inventory in [&revoked, &foreign] {
        assert!(matches!(
            places.preview_move(inventory, ACTOR, BOX_A, BOX_B, pieces(1)),
            Err(PlacementError::Unavailable)
        ));
    }
    assert_eq!(
        places.move_quantity(&revoked, ACTOR, BOX_A, BOX_B, pieces(3)),
        Err(PlacementError::Unavailable)
    );
    places
        .move_quantity(&owner, ACTOR, BOX_A, BOX_B, pieces(8))
        .expect("other move");
    assert_eq!(
        places.move_quantity(&owner, ACTOR, BOX_A, BOX_B, pieces(3)),
        Err(PlacementError::Quantity(QuantityError::Insufficient))
    );
}

#[test]
fn named_preview_requires_both_endpoints_for_each_grant() {
    let lot = tracks(pieces(20));
    let places = lot.placed_at(BOX_A);
    let both = &[BOX_A, BOX_B];
    let actor = Member {
        account: ACTOR,
        role: Role::Editor,
        articles: &[TRACKS.article],
        assigned_slots: both,
        stocktake_grants: both,
        movement_grants: both,
        exact_locations: both,
        movement_histories: &[],
    };
    for articles in [&[][..], &[ArticleId(24)]] {
        let hidden = [Member { articles, ..actor }];
        let inventory = Inventory::new(INVENTORY, &hidden);
        assert!(matches!(
            places.preview_move(&inventory, ACTOR, BOX_A, BOX_B, pieces(1)),
            Err(PlacementError::Unavailable)
        ));
    }
    for one in [&[BOX_A], &[BOX_B]] {
        for member in [
            Member {
                stocktake_grants: one,
                ..actor
            },
            Member {
                movement_grants: one,
                ..actor
            },
            Member {
                exact_locations: one,
                ..actor
            },
            Member {
                assigned_slots: one,
                ..actor
            },
        ] {
            let members = [member];
            let inventory = Inventory::new(INVENTORY, &members);
            for (from, to) in [(BOX_A, BOX_B), (BOX_B, BOX_A)] {
                assert!(matches!(
                    places.preview_move(&inventory, ACTOR, from, to, pieces(1)),
                    Err(PlacementError::Unavailable)
                ));
            }
        }
    }
    let members = [actor];
    let inventory = Inventory::new(INVENTORY, &members);
    let preview = places
        .preview_move(&inventory, ACTOR, BOX_A, BOX_B, pieces(3))
        .expect("grants");
    assert_eq!(preview.source_after, pieces(17));
    assert_eq!(preview.destination_after, pieces(3));
}
