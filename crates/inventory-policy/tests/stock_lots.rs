// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! INV-03 lot transfers and origin conservation for T02.

#![cfg(test)]

#[path = "stock_lots/merge.rs"]
mod merge;
#[path = "stock_lots/restore.rs"]
mod restore;

use spwk_depot_inventory_policy::api::LotUnit::{Metre, Millimetre, Piece};
use spwk_depot_inventory_policy::api::{
    ArticleId, Generation, IndividualisationError, InstanceId, InventoryId, InventoryNumber,
    LotKey, LotQuantity, LotUnit, NumberError, ObjectNumbers, OriginId, QuantityError, RecordId,
    StockLot, TransferError,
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

fn number(value: &str) -> InventoryNumber<'_> {
    InventoryNumber::new(value).expect("valid number")
}

#[test]
fn an_individual_piece_keeps_its_article_and_acquisition_across_renumbering() {
    let source = key(1);
    let mut objects = ObjectNumbers::new(source.instance, source.inventory, source.generation);
    let mut stock = StockLot::new(source, FIRST, pieces(1));
    let mut incoming = StockLot::new(key(2), SECOND, pieces(2));
    incoming
        .transfer_to(&mut stock, SECOND, pieces(2))
        .expect("mix");

    let object = objects
        .individualise(&mut stock, SECOND, RecordId(3), number("007"))
        .expect("one physical object");
    assert_eq!(stock.balance(), pieces(2));
    assert_eq!(stock.origin_balance(SECOND), pieces(1));
    assert_eq!(stock.origin_balance(FIRST), pieces(1));
    assert_eq!(objects.number(object), Some(number("007")));
    objects.renumber(object, number("7")).expect("new number");
    assert_eq!(objects.article(object), Some(source.article));
    assert_eq!(objects.origin(object), Some(SECOND));
    assert_eq!(objects.number(object), Some(number("7")));
}

#[test]
fn every_issued_piece_reconciles_with_its_own_acquisition() {
    let source = key(1);
    let labels = ["A", "B", "C", "D", "E", "F", "G", "H"];
    let limit = u32::try_from(labels.len() / 2).expect("small fixture");
    for first in 1..=limit {
        for second in 1..=limit {
            let mut objects =
                ObjectNumbers::new(source.instance, source.inventory, source.generation);
            let mut stock = StockLot::new(source, FIRST, pieces(u64::from(first)));
            let received = pieces(u64::from(second));
            StockLot::new(key(2), SECOND, received)
                .transfer_to(&mut stock, SECOND, received)
                .expect("combined lot");
            for (id, label) in (1..=first + second).zip(labels) {
                let origin = if id <= second { SECOND } else { FIRST };
                let issued = objects
                    .individualise(&mut stock, origin, RecordId(id), number(label))
                    .expect("one available piece");
                assert_eq!(objects.origin(issued), Some(origin));
                assert_eq!(objects.article(issued), Some(source.article));
                let remaining_first = first - id.saturating_sub(second);
                let remaining_second = second.saturating_sub(id);
                assert_eq!(
                    stock.origin_balance(FIRST),
                    pieces(u64::from(remaining_first))
                );
                assert_eq!(
                    stock.origin_balance(SECOND),
                    pieces(u64::from(remaining_second))
                );
                assert_eq!(stock.balance(), pieces(u64::from(first + second - id)));
            }
        }
    }
}

#[test]
fn unsuccessful_registration_never_consumes_the_last_piece() {
    let source = key(1);
    let mut objects = ObjectNumbers::new(source.instance, source.inventory, source.generation);
    let mut stock = StockLot::new(source, FIRST, pieces(2));
    let previous = objects
        .individualise(&mut stock, FIRST, RecordId(2), number("7"))
        .expect("first object");
    for (id, label, error) in [
        (2, "007", NumberError::DuplicateId),
        (3, "7", NumberError::Occupied),
    ] {
        assert_eq!(
            objects.individualise(&mut stock, FIRST, RecordId(id), number(label)),
            Err(IndividualisationError::Registration(error)),
        );
        assert_eq!(stock.balance(), pieces(1));
        assert_eq!(stock.origin_balance(FIRST), pieces(1));
        assert_eq!(objects.number(previous), Some(number("7")));
    }
    objects
        .individualise(&mut stock, FIRST, RecordId(3), number("007"))
        .expect("last piece");
    assert_eq!(stock.balance(), pieces(0));
    assert_eq!(stock.origin_balance(FIRST), pieces(0));
}

#[test]
fn rejected_withdrawals_leave_the_identity_and_number_free() {
    let source = key(1);
    let mut objects = ObjectNumbers::new(source.instance, source.inventory, source.generation);
    for (balance, origin, error) in [
        (pieces(0), FIRST, QuantityError::Insufficient),
        (pieces(2), SECOND, QuantityError::Insufficient),
        (amount(Metre, 1, 0), FIRST, QuantityError::Unit),
    ] {
        let mut stock = StockLot::new(source, FIRST, balance);
        assert_eq!(
            objects.individualise(&mut stock, origin, RecordId(5), number("7")),
            Err(IndividualisationError::Quantity(error)),
        );
        assert_eq!(stock.balance(), balance);
        assert_eq!(stock.origin_balance(FIRST), balance);
    }
    for foreign in [
        LotKey {
            instance: InstanceId(5),
            ..source
        },
        LotKey {
            generation: Generation(12),
            ..source
        },
        LotKey {
            inventory: InventoryId(9),
            ..source
        },
    ] {
        let mut stock = StockLot::new(foreign, FIRST, pieces(1));
        assert_eq!(
            objects.individualise(&mut stock, FIRST, RecordId(5), number("7")),
            Err(IndividualisationError::Registration(
                NumberError::Unavailable
            )),
        );
        assert_eq!(stock.balance(), pieces(1));
    }
    let mut stock = StockLot::new(source, FIRST, pieces(1));
    objects
        .individualise(&mut stock, FIRST, RecordId(5), number("7"))
        .expect("still available");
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
        assert_eq!(
            source.merge_into(&mut target),
            Err(TransferError::IncompatibleLots)
        );
        assert_eq!(source, StockLot::new(key(1), FIRST, pieces(1)));
        assert_eq!(target, StockLot::new(other, SECOND, pieces(3)));
    }
}
