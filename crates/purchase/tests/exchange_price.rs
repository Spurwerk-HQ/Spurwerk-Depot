// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! SYNC-01 price precision after structural checks and financial authorisation.

#![cfg(test)]

use core::fmt::Write as _;
use std::io::{self, Write as _};

use spwk_depot_purchase::api::{Currency, ExchangePrice, Price, PriceError};

#[test]
fn keep_the_recorded_scale_while_checking_whole_minor_units() {
    for (coefficient, scale) in [(12, 0), (120, 1), (1_200, 2), (12_000, 3)] {
        let amount = ExchangePrice::new(*b"EUR", coefficient, scale).unwrap();
        assert_eq!(amount.minor_units(), 1_200);
        assert_eq!(
            amount.recorded(),
            Price {
                currency: Currency::Euro,
                coefficient,
                scale
            }
        );
    }
    let francs = ExchangePrice::new(*b"CHF", 12_340, 3).unwrap();
    assert_eq!(francs.recorded().currency, Currency::SwissFranc);
    assert_eq!(francs.minor_units(), 1_234);
    assert_eq!(
        ExchangePrice::new(*b"CHF", 12_341, 3),
        Err(PriceError::Inexact)
    );
}

#[test]
fn reject_unknown_precision_even_for_a_free_item() {
    for code in [*b"XXX", *b"ZZZ", *b"eur"] {
        assert_eq!(
            ExchangePrice::new(code, 0, 0),
            Err(PriceError::UnknownCurrency)
        );
    }
}

#[test]
fn check_the_original_range_before_rescaling() {
    for scale in 0..=3 {
        let limit = 1_000_000_000 * 10_u64.pow(u32::from(scale));
        assert!(ExchangePrice::new(*b"KWD", limit - 1, scale).is_ok());
        for coefficient in [limit, u64::MAX] {
            assert_eq!(
                ExchangePrice::new(*b"JPY", coefficient, scale),
                Err(PriceError::Range)
            );
        }
    }
    for scale in [4, u8::MAX] {
        assert_eq!(
            ExchangePrice::new(*b"EUR", 0, scale),
            Err(PriceError::Range)
        );
    }
}

#[test]
fn price_precision() -> io::Result<()> {
    let mut trace = String::new();
    for code in [*b"EUR", *b"CHF", *b"JPY", *b"KWD", *b"XXX"] {
        for (coefficient, scale) in [
            (0, 0),
            (1, 0),
            (10, 1),
            (120, 2),
            (1_200, 3),
            (1_201, 3),
            (12_550, 2),
            (999_999_999_999, 3),
            (999_999_999_990, 3),
            (999_999_999_000, 3),
        ] {
            match ExchangePrice::new(code, coefficient, scale) {
                Ok(amount) => write!(trace, "{},", amount.minor_units()).unwrap(),
                Err(PriceError::Inexact) => trace.push_str("X,"),
                Err(PriceError::UnknownCurrency) => trace.push_str("U,"),
                Err(error) => panic!("unexpected refusal {error:?}"),
            }
        }
    }
    let cents = "0,100,100,120,120,X,12550,X,99999999999,99999999900,";
    let yen = "0,1,1,X,X,X,X,X,X,999999999,";
    let fils = "0,1000,1000,1200,1200,1201,125500,999999999999,999999999990,999999999000,";
    assert_eq!(
        trace,
        format!("{cents}{cents}{yen}{fils}{}", "U,".repeat(10))
    );
    writeln!(io::stdout().lock(), "price-precision-v1 {trace}")
}
