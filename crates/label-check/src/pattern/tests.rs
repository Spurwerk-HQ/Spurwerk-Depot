// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Checks for the synthetic print geometry and independently decoded identifiers.

use anyd::Symbology;

use super::Pattern;

#[test]
fn qr_has_four_clear_modules_on_each_side() {
    let code = Pattern::qr().unwrap();
    assert_eq!((code.width, code.height), (232, 232));
    let pixels = code.pixels().unwrap();
    let rows: Vec<_> = pixels.chunks_exact(code.width).collect();
    for (y, row) in rows.iter().enumerate() {
        for (x, value) in row.iter().enumerate() {
            if !(32..200).contains(&x) || !(32..200).contains(&y) {
                assert_eq!(*value, 255);
            }
        }
    }
    assert_eq!(rows[32][32], 0);
    assert_eq!(rows[32][199], 0);
    assert_eq!(rows[199][32], 0);
    code.verify(Symbology::QrCode).unwrap();
}

#[test]
fn code_128_preserves_the_leading_zero_and_both_quiet_zones() {
    let code = Pattern::code128().unwrap();
    assert_eq!((code.width, code.height), (660, 160));
    for row in code.pixels().unwrap().chunks_exact(code.width) {
        assert_eq!(row[..40], [255; 40]);
        assert_eq!(row[620..], [255; 40]);
        assert_eq!(row[40], 0);
        assert_eq!(row[619], 0);
    }
    code.verify(Symbology::Code128).unwrap();
}

#[test]
fn blank_or_misidentified_symbols_fail_the_trial() {
    let mut code = Pattern::qr().unwrap();
    assert!(code.verify(Symbology::Code128).is_err());
    code.ink.clear();
    assert!(code.verify(Symbology::QrCode).is_err());
}

#[test]
fn ink_may_not_wrap_into_the_next_row() {
    let mut code = Pattern::qr().unwrap();
    code.ink[0].x = code.width - 1;
    assert!(matches!(code.pixels(), Err(super::Error::Bounds)));
}
