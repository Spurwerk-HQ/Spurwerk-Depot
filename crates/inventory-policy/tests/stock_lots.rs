// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! INV-03 lot transfers and origin conservation for T02.

#![cfg(test)]

use spwk_depot_inventory_policy::api::LotUnit::{Metre, Millimetre, Piece};
use spwk_depot_inventory_policy::api::{
    ArticleId, Generation, InstanceId, InventoryId, LotKey, LotQuantity, LotUnit, OriginId,
    QuantityError, RecordId, StockLot, TransferError,
};

const FIRST: OriginId = OriginId(17);
const SECOND: OriginId = OriginId(49);

fn key(id: u32) -> LotKey {
    LotKey {
        instance: InstanceId(4),
        inventory: InventoryId(8),
        generation: Generation(11),
        article: ArticleId(23),
        lot: RecordId(id),
    }
}

fn amount(unit: LotUnit, digits: u64, scale: u8) -> LotQuantity {
    LotQuantity::new(unit, digits, scale).expect("valid synthetic quantity")
}

fn pieces(count: u64) -> LotQuantity {
    amount(Piece, count, 0)
}

#[test]
fn split_and_merge_keep_each_purchase_distinct() {
    for count in 1..=12 {
        for take in 1..=count {
            let mut source = StockLot::new(key(1), FIRST, pieces(count));
            let mut target = StockLot::new(key(2), SECOND, pieces(3));
            source
                .transfer_to(&mut target, FIRST, pieces(take))
                .expect("split");
            assert_eq!(source.balance(), pieces(count - take));
            assert_eq!(source.origin_balance(FIRST), pieces(count - take));
            assert_eq!(target.balance(), pieces(3 + take));
            assert_eq!(target.origin_balance(FIRST), pieces(take));
            assert_eq!(target.origin_balance(SECOND), pieces(3));
            target
                .transfer_to(&mut source, FIRST, pieces(take))
                .expect("return");
            assert_eq!(source, StockLot::new(key(1), FIRST, pieces(count)));
            assert_eq!(target, StockLot::new(key(2), SECOND, pieces(3)));
        }
    }
}

#[test]
fn each_origin_can_only_spend_its_own_stock() {
    let mut source = StockLot::new(key(1), FIRST, pieces(9));
    let mut target = StockLot::new(key(2), SECOND, pieces(3));
    source
        .transfer_to(&mut target, FIRST, pieces(9))
        .expect("combine");
    for origin in [SECOND, OriginId(24)] {
        assert_eq!(
            target.transfer_to(&mut source, origin, pieces(4)),
            Err(TransferError::Quantity(QuantityError::Insufficient))
        );
        assert_eq!(source.balance(), pieces(0));
        assert_eq!(target.balance(), pieces(12));
        assert_eq!(target.origin_balance(SECOND), pieces(3));
        assert_eq!(target.origin_balance(FIRST), pieces(9));
    }
}

#[test]
fn lengths_keep_the_precision_of_each_lot() {
    let mut cable = StockLot::new(key(1), FIRST, amount(Metre, 1250, 3));
    let mut cut = StockLot::new(key(2), FIRST, amount(Millimetre, 0, 2));
    cable
        .transfer_to(&mut cut, FIRST, amount(Metre, 5, 1))
        .expect("half metre");
    assert_eq!(cable.balance(), amount(Metre, 750, 3));
    assert_eq!(cut.balance(), amount(Millimetre, 50_000, 2));
    assert_eq!(cut.origin_balance(FIRST), cut.balance());
    cut.transfer_to(&mut cable, FIRST, amount(Millimetre, 500, 0))
        .expect("return");
    assert_eq!(cut.balance(), amount(Millimetre, 0, 2));
    assert_eq!(cable.balance(), amount(Metre, 1250, 3));
}

#[test]
fn failed_credit_or_debit_leaves_both_lots_intact() {
    for (stock, previous, movement, refusal) in [
        (
            pieces(1),
            pieces(999_999_999),
            pieces(1),
            QuantityError::Range,
        ),
        (pieces(1), pieces(0), pieces(0), QuantityError::ZeroMovement),
        (
            pieces(1),
            amount(Metre, 0, 3),
            pieces(1),
            QuantityError::Unit,
        ),
        (
            amount(Millimetre, 2, 3),
            amount(Metre, 1, 3),
            amount(Millimetre, 1, 3),
            QuantityError::Inexact,
        ),
        (
            amount(Metre, 1, 3),
            amount(Millimetre, 2, 3),
            amount(Millimetre, 1, 3),
            QuantityError::Inexact,
        ),
    ] {
        let mut source = StockLot::new(key(1), FIRST, stock);
        let mut target = StockLot::new(key(2), SECOND, previous);
        assert_eq!(
            source.transfer_to(&mut target, FIRST, movement),
            Err(TransferError::Quantity(refusal))
        );
        assert_eq!(source, StockLot::new(key(1), FIRST, stock));
        assert_eq!(target, StockLot::new(key(2), SECOND, previous));
    }
}

#[test]
fn reject_aliases_and_mismatched_article_or_inventory_scopes() {
    for other in [
        key(1),
        LotKey {
            instance: InstanceId(5),
            ..key(2)
        },
        LotKey {
            generation: Generation(12),
            ..key(2)
        },
        LotKey {
            article: ArticleId(24),
            ..key(2)
        },
        LotKey {
            inventory: InventoryId(9),
            ..key(2)
        },
    ] {
        let mut source = StockLot::new(key(1), FIRST, pieces(1));
        let mut target = StockLot::new(other, SECOND, pieces(3));
        assert_eq!(
            source.transfer_to(&mut target, FIRST, pieces(1)),
            Err(TransferError::IncompatibleLots)
        );
        assert_eq!(source, StockLot::new(key(1), FIRST, pieces(1)));
        assert_eq!(target, StockLot::new(other, SECOND, pieces(3)));
    }
}
