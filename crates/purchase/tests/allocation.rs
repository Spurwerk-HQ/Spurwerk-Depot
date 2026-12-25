// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T01 synthetic checks for one set price and optional shares.

#![cfg(test)]

use spwk_depot_purchase::api::{AllocationError, Currency, Position, PositionId, Price};

fn position(id: u64, weight: u64) -> Position {
    Position {
        id: PositionId(id),
        weight,
    }
}

fn euros(coefficient: u64) -> Price {
    Price {
        currency: Currency::Euro,
        coefficient,
        scale: 2,
    }
}

#[test]
fn the_lowest_stable_id_gets_the_extra_cent_whatever_the_input_order() {
    let price = euros(1_000);
    let mut positions = [position(21, 1), position(42, 1), position(8, 1)];
    let shares = price.allocate(&positions).expect("three equal weights");
    assert_eq!(shares.len(), 3);
    assert_eq!(shares[&PositionId(8)], euros(334));
    assert_eq!(shares[&PositionId(21)], euros(333));
    assert_eq!(shares[&PositionId(42)], euros(333));

    positions.reverse();
    assert_eq!(price.allocate(&positions), Ok(shares));
    assert_eq!(
        price,
        euros(1_000),
        "a request must leave the single charge intact"
    );
}

#[test]
fn the_two_largest_fractions_win_over_lower_ids_and_larger_weights() {
    let price = Price {
        currency: Currency::SwissFranc,
        coefficient: 10,
        scale: 3,
    };
    let positions = [position(1, 9), position(2, 2), position(3, 1)];
    let shares = price.allocate(&positions).expect("three unequal weights");
    for (id, coefficient) in [(1, 7), (2, 2), (3, 1)] {
        assert_eq!(
            shares[&PositionId(id)],
            Price {
                coefficient,
                ..price
            }
        );
    }
}

#[test]
fn duplicate_positions_cannot_hide_a_share() {
    let positions = [position(11, 1), position(22, 3), position(11, 2)];
    assert_eq!(
        euros(1_000).allocate(&positions),
        Err(AllocationError::DuplicatePosition)
    );
}

#[test]
fn empty_or_all_zero_weights_have_no_proportional_split() {
    assert_eq!(euros(100).allocate(&[]), Err(AllocationError::NoWeight));
    let positions = [position(1, 0), position(2, 0)];
    assert_eq!(
        euros(0).allocate(&positions),
        Err(AllocationError::NoWeight)
    );
}

#[test]
fn a_free_item_and_a_zero_weight_have_exact_zero_shares() {
    let positions = [position(1, 0), position(2, 1)];
    for price in [euros(0), euros(1)] {
        let shares = price.allocate(&positions).expect("one positive weight");
        assert_eq!(shares[&PositionId(1)], euros(0));
        assert_eq!(shares[&PositionId(2)], price);
    }
}

#[test]
fn large_products_and_weight_sums_can_exceed_the_input_width() {
    let positions = [position(2, u64::MAX), position(1, u64::MAX)];
    let shares = euros(u64::MAX)
        .allocate(&positions)
        .expect("full-width inputs");
    assert_eq!(shares[&PositionId(1)], euros(u64::MAX / 2 + 1));
    assert_eq!(shares[&PositionId(2)], euros(u64::MAX / 2));
}

#[test]
fn small_weight_combinations_conserve_the_total_within_each_fractional_quota() {
    for first in 0..=4 {
        for second in 0..=4 {
            for third in 0..=4 {
                let total = first + second + third;
                if total == 0 {
                    continue;
                }
                let positions = [position(3, first), position(1, second), position(2, third)];
                for amount in 0..=50 {
                    let price = Price {
                        currency: Currency::Euro,
                        coefficient: amount,
                        scale: 0,
                    };
                    let shares = price.allocate(&positions).expect("positive total weight");
                    let mut sum = 0;
                    for position in positions {
                        let share = shares[&position.id];
                        let numerator = amount * position.weight;
                        let lower = numerator / total;
                        let upper = numerator.div_ceil(total);
                        assert!((lower..=upper).contains(&share.coefficient));
                        assert_eq!(share.scale, price.scale);
                        assert_eq!(share.currency, price.currency);
                        sum += share.coefficient;
                    }
                    assert_eq!(sum, amount, "positions {positions:?}");
                }
            }
        }
    }
}
