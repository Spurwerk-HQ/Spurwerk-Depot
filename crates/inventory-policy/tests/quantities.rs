// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Exact balances and requested precision after a synthetic stock movement.

#![cfg(test)]

use std::io;

use spwk_depot_inventory_policy::api::LotUnit::{Metre, Millimetre, Piece};
use spwk_depot_inventory_policy::api::{LotQuantity, LotUnit, QuantityError};

fn amount(unit: LotUnit, digits: u64, scale: u8) -> LotQuantity {
    LotQuantity::new(unit, digits, scale).expect("valid synthetic quantity")
}

#[test]
fn preserve_the_recorded_precision_when_splitting_stock() {
    let stock = amount(Metre, 1_250, 3);
    let half = amount(Metre, 500, 3);
    let remainder = amount(Metre, 750, 3);
    assert_eq!(stock.remaining_after(half, Metre, 3), Ok(remainder));
    assert_ne!(half, amount(Metre, 5, 1));
    assert_eq!(
        stock.remaining_after(amount(Millimetre, 500, 0), Metre, 3),
        Ok(remainder)
    );
    assert_eq!(
        remainder.remaining_after(remainder, Millimetre, 0),
        Ok(amount(Millimetre, 0, 0))
    );
}

#[test]
fn keep_a_single_micrometre_or_refuse_the_requested_precision() {
    let stock = amount(Metre, 1, 0);
    let cut = amount(Millimetre, 999_999, 3);
    assert_eq!(
        stock.remaining_after(cut, Millimetre, 3),
        Ok(amount(Millimetre, 1, 3))
    );
    assert_eq!(
        stock.remaining_after(cut, Metre, 3),
        Err(QuantityError::Inexact)
    );
    assert_eq!(
        cut.remaining_after(stock, Millimetre, 3),
        Err(QuantityError::Insufficient)
    );
}

#[test]
fn reject_invalid_precision_and_excess_digits_before_scaling() {
    for (unit, digits, scale) in [(Piece, 10, 1), (Metre, 0, 4), (Millimetre, 1, u8::MAX)] {
        assert_eq!(
            LotQuantity::new(unit, digits, scale),
            Err(QuantityError::Scale)
        );
    }
    for (unit, digits, scale) in [
        (Piece, 1_000_000_000, 0),
        (Millimetre, 1_000_000_000_000, 3),
        (Metre, u64::MAX, 3),
    ] {
        assert_eq!(
            LotQuantity::new(unit, digits, scale),
            Err(QuantityError::Range)
        );
    }
    let stock = amount(Metre, 999_999_999_999, 3);
    let cut = amount(Millimetre, 1, 0);
    assert_eq!(
        stock.remaining_after(cut, Metre, 3),
        Ok(amount(Metre, 999_999_999_998, 3))
    );
    assert_eq!(
        stock.remaining_after(cut, Millimetre, 3),
        Err(QuantityError::Range)
    );
    assert_eq!(
        stock.remaining_after(cut, Metre, u8::MAX),
        Err(QuantityError::Scale)
    );
}

#[test]
fn distinguish_counts_from_lengths_even_at_zero_balance() {
    let stock = amount(Piece, 1, 0);
    let empty = amount(Piece, 0, 0);
    assert_eq!(
        stock.remaining_after(empty, Piece, 0),
        Err(QuantityError::ZeroMovement)
    );
    assert_eq!(
        empty.remaining_after(stock, Piece, 0),
        Err(QuantityError::Insufficient)
    );
    assert_eq!(
        stock.remaining_after(amount(Metre, 1, 0), Piece, 0),
        Err(QuantityError::Unit)
    );
    assert_eq!(
        stock.remaining_after(stock, Metre, 0),
        Err(QuantityError::Unit)
    );
    assert_eq!(stock.remaining_after(stock, Piece, 0), Ok(empty));
}

#[test]
fn lot_remainders() -> io::Result<()> {
    use std::io::Write as _;

    let inputs = [
        amount(Piece, 0, 0),
        amount(Piece, 1, 0),
        amount(Piece, 999_999_999, 0),
        amount(Millimetre, 1, 3),
        amount(Millimetre, 1, 2),
        amount(Millimetre, 500, 0),
        amount(Millimetre, 999_999, 3),
        amount(Millimetre, 999_999_999_999, 3),
        amount(Metre, 0, 3),
        amount(Metre, 5, 1),
        amount(Metre, 1, 0),
        amount(Metre, 1_250, 3),
        amount(Metre, 999_999_999_999, 3),
    ];
    let mut trace = Vec::new();
    let mut exact = 0;
    for balance in inputs {
        for movement in inputs {
            for (unit, scale) in [(Piece, 0), (Millimetre, 3), (Metre, 3), (Metre, 2)] {
                match balance.remaining_after(movement, unit, scale) {
                    Ok(value) => {
                        exact += 1;
                        let digits = value.digits();
                        assert_eq!(value, amount(unit, digits, scale));
                        write!(trace, "{digits:012}")?;
                    }
                    Err(_) => trace.extend_from_slice(b"------------"),
                }
            }
        }
    }
    assert_eq!(exact, 79, "exact remainders in the comparison matrix");
    let mut output = io::stdout().lock();
    output.write_all(b"quantities-v1 ")?;
    output.write_all(&trace)?;
    writeln!(output)
}
