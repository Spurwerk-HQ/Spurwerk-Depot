// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Whole-lot combinations preserve each acquisition independently.

use spwk_depot_inventory_policy::api::LotUnit::{Metre, Millimetre};
use spwk_depot_inventory_policy::api::{
    OriginId, OriginRow, QuantityError, StockLot, TransferError,
};

use super::{FIRST, SECOND};

fn restored_lot(id: u32, amounts: [u64; 3]) -> StockLot {
    let key = super::key(id);
    let shares: Vec<_> = [FIRST, SECOND, OriginId(99)]
        .into_iter()
        .zip(amounts)
        .filter(|&(_, count)| count > 0)
        .map(|(origin, count)| OriginRow::new(key, origin, super::pieces(count)))
        .collect();
    StockLot::restore(key, super::pieces(amounts.iter().sum()), &shares).expect("exact shares")
}

#[test]
fn merging_combines_shared_acquisitions_and_preserves_distinct_ones() {
    for first in 1..=7 {
        for second in 1..=13 {
            for shared in 0..=3 {
                for separate in 0..=3 {
                    let mut lot = restored_lot(1, [first, second, 0]);
                    let mut target = restored_lot(2, [shared, 0, separate]);

                    lot.merge_into(&mut target).expect("compatible lots");

                    assert_eq!(lot, restored_lot(1, [0; 3]));
                    assert_eq!(target, restored_lot(2, [first + shared, second, separate]));
                }
            }
        }
    }
}

#[test]
fn an_exact_total_cannot_hide_a_late_fractional_share() {
    let source = super::key(1);
    let half = super::amount(Millimetre, 5, 1);
    let rows = [
        OriginRow::new(source, FIRST, super::amount(Millimetre, 10, 1)),
        OriginRow::new(source, SECOND, half),
        OriginRow::new(source, OriginId(99), half),
    ];
    let total = super::amount(Millimetre, 20, 1);
    let original = || StockLot::restore(source, total, &rows).expect("exact sum");
    let mut lot = original();
    let destination = || StockLot::new(super::key(2), FIRST, super::amount(Metre, 1, 3));
    let mut target = destination();

    assert_eq!(
        lot.merge_into(&mut target),
        Err(TransferError::Quantity(QuantityError::Inexact))
    );
    assert_eq!(lot, original());
    assert_eq!(target, destination());

    let mut precise = StockLot::new(super::key(3), SECOND, super::amount(Millimetre, 10, 1));
    lot.merge_into(&mut precise).expect("all shares fit");
    assert_eq!(precise.balance(), super::amount(Millimetre, 30, 1));
    assert_eq!(
        precise.origin_balance(SECOND),
        super::amount(Millimetre, 15, 1)
    );
    assert_eq!(precise.origin_balance(OriginId(99)), half);
}

#[test]
fn compatible_lengths_keep_the_destination_unit_and_scale() {
    let mut lot = StockLot::new(super::key(1), FIRST, super::amount(Millimetre, 50, 1));
    let mut target = StockLot::new(super::key(2), SECOND, super::amount(Metre, 1, 3));
    lot.merge_into(&mut target).expect("exact metres");
    assert_eq!(target.balance(), super::amount(Metre, 6, 3));
    assert_eq!(target.origin_balance(FIRST), super::amount(Metre, 5, 3));
    assert_eq!(lot.balance(), super::amount(Millimetre, 0, 1));
}

#[test]
fn an_empty_source_overflow_or_mixed_units_leave_both_lots_intact() {
    for (stock, previous, refusal) in [
        (
            super::pieces(0),
            super::pieces(2),
            QuantityError::ZeroMovement,
        ),
        (
            super::pieces(1),
            super::pieces(999_999_999),
            QuantityError::Range,
        ),
        (
            super::pieces(1),
            super::amount(Metre, 0, 3),
            QuantityError::Unit,
        ),
    ] {
        let mut lot = StockLot::new(super::key(1), FIRST, stock);
        let mut target = StockLot::new(super::key(2), SECOND, previous);
        assert_eq!(
            lot.merge_into(&mut target),
            Err(TransferError::Quantity(refusal))
        );
        assert_eq!(lot, StockLot::new(super::key(1), FIRST, stock));
        assert_eq!(target, StockLot::new(super::key(2), SECOND, previous));
    }
}
