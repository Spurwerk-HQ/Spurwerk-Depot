// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! INV-05 and T01 totals over the authorised lines of one inventory.

#![cfg(test)]

use spwk_depot_purchase::api::{
    Currency, LineTotals, Price, PurchaseLine, PurchaseLineId, TotalError,
};

fn price(currency: Currency, coefficient: u64, scale: u8) -> Price {
    Price {
        currency,
        coefficient,
        scale,
    }
}

fn line(id: u64, price: Price) -> PurchaseLine {
    PurchaseLine {
        id: PurchaseLineId(id),
        price: Some(price),
    }
}

#[test]
fn a_set_counts_once_and_a_separate_line_at_the_same_price_counts_again() {
    let charge = price(Currency::Euro, 1000, 2);
    let set = line(1, charge);
    let second = line(2, charge);
    let lines = [set, set, second, set];
    let totals = LineTotals::calculate(&lines).expect("two distinct charges");
    assert_eq!(
        totals.subtotal(Currency::Euro),
        Some(price(Currency::Euro, 2000, 2))
    );
    assert_eq!(totals.unpriced_lines(), 0);
}

#[test]
fn missing_and_free_remain_distinct_even_with_repeated_links() {
    let missing = PurchaseLine {
        id: PurchaseLineId(1),
        price: None,
    };
    let free = price(Currency::SwissFranc, 0, 2);
    let totals = LineTotals::calculate(&[missing, line(2, free), missing])
        .expect("one known and one unknown charge");
    assert_eq!(totals.unpriced_lines(), 1);
    assert_eq!(totals.subtotal(Currency::SwissFranc), Some(free));
    assert_eq!(totals.subtotal(Currency::Euro), None);
}

#[test]
fn conflicting_repetitions_do_not_select_a_winner() {
    let known = line(7, price(Currency::Euro, 10, 0));
    for other in [
        line(7, price(Currency::Euro, 11, 0)),
        line(7, price(Currency::Euro, 1000, 2)),
        line(7, price(Currency::Yen, 10, 0)),
        PurchaseLine {
            id: known.id,
            price: None,
        },
    ] {
        for lines in [[known, other], [other, known]] {
            assert_eq!(
                LineTotals::calculate(&lines),
                Err(TotalError::ConflictingLine)
            );
        }
    }
}

#[test]
fn changing_order_or_scale_preserves_exact_amounts_and_separate_currencies() {
    let yen = price(Currency::Yen, 15, 0);
    for a in 0..=10 {
        for b in 0..=10 {
            let expected = price(Currency::Euro, a * 100 + b, 3);
            for (coarse, fine) in [(1, 2), (2, 1)] {
                let first = line(coarse, price(Currency::Euro, a, 1));
                let second = line(fine, price(Currency::Euro, b, 3));
                let third = line(3, yen);
                for lines in [[first, second, third], [third, second, first]] {
                    let totals = LineTotals::calculate(&lines).expect("small coefficients");
                    assert_eq!(totals.subtotal(Currency::Euro), Some(expected), "{lines:?}");
                    assert_eq!(totals.subtotal(Currency::Yen), Some(yen));
                }
            }
        }
    }
}

#[test]
fn overflow_is_reported_without_rounding_or_dropping_zeroes() {
    let largest = line(1, price(Currency::Euro, u64::MAX, 0));
    for extra in [
        price(Currency::Euro, 1, 0),
        price(Currency::Euro, 0, 1),
        price(Currency::Euro, 1, u8::MAX),
    ] {
        assert_eq!(
            LineTotals::calculate(&[largest, line(2, extra)]),
            Err(TotalError::Overflow)
        );
    }
    let tiny = price(Currency::Euro, 1, u8::MAX);
    let zero = line(1, price(Currency::Euro, 0, 0));
    let totals = LineTotals::calculate(&[zero, line(2, tiny)]).expect("zero scales exactly");
    assert_eq!(totals.subtotal(Currency::Euro), Some(tiny));
}
