// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! INV-03 recovery of a mixed lot from one authorised snapshot.

use spwk_depot_inventory_policy::api::LotUnit::{Metre, Millimetre};
use spwk_depot_inventory_policy::api::{
    ArticleId, Generation, InstanceId, InventoryId, LotKey, ObjectNumbers, OriginError, OriginRow,
    QuantityError, RecordId, StockLot, TransferError,
};

use super::{FIRST, SECOND};

#[test]
fn restored_shares_fund_only_the_selected_acquisition() {
    let source = super::key(1);
    let shares = [
        OriginRow::new(source, SECOND, super::pieces(13)),
        OriginRow::new(source, FIRST, super::pieces(7)),
    ];
    let mut stock = StockLot::restore(source, super::pieces(20), &shares).expect("complete lot");
    let mut target = StockLot::new(super::key(2), FIRST, super::pieces(0));
    assert_eq!(
        stock.transfer_to(&mut target, FIRST, super::pieces(8)),
        Err(TransferError::Quantity(QuantityError::Insufficient))
    );
    assert_eq!(
        target,
        StockLot::new(super::key(2), FIRST, super::pieces(0))
    );
    assert_eq!(stock.balance(), super::pieces(20));
    stock
        .transfer_to(&mut target, SECOND, super::pieces(8))
        .expect("funded");
    assert_eq!(stock.origin_balance(FIRST), super::pieces(7));
    assert_eq!(stock.origin_balance(SECOND), super::pieces(5));
    assert_eq!(stock.balance(), super::pieces(12));
    assert_eq!(target.origin_balance(SECOND), super::pieces(8));
    assert_eq!(target.balance(), super::pieces(8));
}

#[test]
fn shares_must_cover_the_whole_lot_in_its_exact_representation() {
    let source = super::key(1);
    let metre = |digits| super::amount(Metre, digits, 3);
    let first = OriginRow::new(source, FIRST, metre(500));
    let second = |value| OriginRow::new(source, SECOND, value);
    let restore = |last| StockLot::restore(source, metre(1_250), &[first, last]);

    assert_eq!(restore(first), Err(OriginError::Duplicate));
    assert_eq!(restore(second(metre(749))), Err(OriginError::Incomplete));
    assert_eq!(
        restore(second(metre(751))),
        Err(OriginError::Quantity(QuantityError::Insufficient))
    );
    assert_eq!(
        restore(second(metre(0))),
        Err(OriginError::Quantity(QuantityError::ZeroMovement))
    );
    for changed in [
        super::amount(Metre, 75, 2),
        super::amount(Millimetre, 750, 0),
        super::pieces(1),
    ] {
        assert_eq!(restore(second(changed)), Err(OriginError::Representation));
    }
    let stock = restore(second(metre(750))).expect("exact 1.250 m");
    assert_eq!(stock.origin_balance(SECOND), metre(750));
    assert_eq!(
        StockLot::restore(source, super::pieces(0), &[]),
        Ok(StockLot::new(source, FIRST, super::pieces(0)))
    );
    assert_eq!(
        StockLot::restore(source, super::pieces(1), &[]),
        Err(OriginError::Incomplete)
    );
}

#[test]
fn every_acquisition_must_belong_to_the_same_snapshot() {
    let source = super::key(1);
    for other in [
        super::key(2),
        LotKey {
            generation: Generation(12),
            ..source
        },
        LotKey {
            inventory: InventoryId(9),
            ..source
        },
        LotKey {
            instance: InstanceId(5),
            ..source
        },
        LotKey {
            article: ArticleId(24),
            ..source
        },
    ] {
        let shares = [
            OriginRow::new(source, FIRST, super::pieces(1)),
            OriginRow::new(other, SECOND, super::pieces(1)),
        ];
        assert_eq!(
            StockLot::restore(source, super::pieces(2), &shares),
            Err(OriginError::Unavailable)
        );
    }
}

#[test]
fn restored_stock_keeps_the_purchase_on_the_individual_object() {
    let source = super::key(1);
    let mut objects = ObjectNumbers::new(source.instance, source.inventory, source.generation);
    let mut stock = StockLot::restore(
        source,
        super::pieces(3),
        &[
            OriginRow::new(source, FIRST, super::pieces(2)),
            OriginRow::new(source, SECOND, super::pieces(1)),
        ],
    )
    .expect("mixed stock");
    let object = objects
        .individualise(&mut stock, SECOND, RecordId(3), super::number("007"))
        .expect("one available piece");
    assert_eq!(objects.origin(object), Some(SECOND));
    assert_eq!(objects.article(object), Some(source.article));
    assert_eq!(stock.origin_balance(SECOND), super::pieces(0));
    assert_eq!(stock.origin_balance(FIRST), stock.balance());
    assert_eq!(stock.balance(), super::pieces(2));
}
