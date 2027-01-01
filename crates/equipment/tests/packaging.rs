// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! INV-01 and INV-11 checks for decoded packaging identifiers.

#![cfg(test)]

use spwk_depot_equipment::api::{
    ArticleNumber, DecodedEan, Gtin, GtinError, IdentifierSource, WagonArticle, WagonCategory,
};

const SMALL: [u8; 8] = [0, 0, 1, 2, 0, 3, 4, 0];
const LONG: [u8; 13] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0, 1, 2];

#[test]
fn checking_a_number_leaves_the_article_unchanged_until_confirmation() {
    let mut article =
        WagonArticle::new("007-A", WagonCategory::Coach).expect("non-blank designation");
    let candidate = Gtin::try_from(DecodedEan::Ean8(SMALL)).expect("valid synthetic check digit");
    assert_eq!(candidate.digits(), "00120340");
    assert_eq!(article.gtin(), None);
    article.confirm_gtin(candidate, IdentifierSource::KeyboardScanner);
    let stored = article.gtin().expect("confirmed trade item number");
    assert_eq!(stored.number.digits(), "00120340");
    assert_eq!(stored.source, IdentifierSource::KeyboardScanner);
    assert_eq!(article.designation(), "007-A");
}

#[test]
fn a_new_candidate_keeps_the_existing_value_and_source_until_confirmed() {
    let mut article =
        WagonArticle::new("Wagon", WagonCategory::Freight).expect("non-blank designation");
    let first = Gtin::try_from(DecodedEan::Ean13(LONG)).expect("valid synthetic check digit");
    article.confirm_gtin(first, IdentifierSource::Camera);
    let mut invalid = LONG;
    invalid[12] = 0;
    assert_eq!(
        Gtin::try_from(DecodedEan::Ean13(invalid)),
        Err(GtinError::CheckDigit)
    );
    let second = Gtin::try_from(DecodedEan::Ean8(SMALL)).expect("valid synthetic check digit");
    let stored = article.gtin().expect("confirmed trade item number");
    assert_eq!(stored.number.digits(), "0123456789012");
    assert_eq!(stored.source, IdentifierSource::Camera);
    article.confirm_gtin(second, IdentifierSource::Manual);
    let stored = article.gtin().expect("confirmed trade item number");
    assert_eq!(stored.number.digits(), "00120340");
    assert_eq!(stored.source, IdentifierSource::Manual);
}

#[test]
fn the_manufacturer_number_and_gtin_have_separate_sources() {
    let mut article =
        WagonArticle::new("Wagon", WagonCategory::Coach).expect("non-blank designation");
    let code = ArticleNumber::new("00a-2/7 A").expect("printable catalogue number");
    assert_eq!(article.article_number(), None);
    article.confirm_article_number(code, IdentifierSource::KeyboardScanner);
    assert_eq!(article.gtin(), None);

    let gtin = Gtin::try_from(DecodedEan::Ean8(SMALL)).expect("valid synthetic check digit");
    article.confirm_gtin(gtin, IdentifierSource::Camera);
    let catalogue = article
        .article_number()
        .expect("confirmed manufacturer number");
    assert_eq!(catalogue.number.text(), "00a-2/7 A");
    assert_eq!(catalogue.source, IdentifierSource::KeyboardScanner);

    let numeric = ArticleNumber::new("0123456789012").expect("printable catalogue number");
    article.confirm_article_number(numeric, IdentifierSource::Manual);
    let replacement = article
        .article_number()
        .expect("confirmed manufacturer number");
    assert_eq!(replacement.number, numeric);
    assert_eq!(replacement.source, IdentifierSource::Manual);
    let trade_item = article.gtin().expect("confirmed trade item number");
    assert_eq!(trade_item.number.digits(), "00120340");
    assert_eq!(trade_item.source, IdentifierSource::Camera);
}

#[test]
fn an_article_number_requires_printable_content() {
    for invalid in ["", "  ", "\u{a0}", "00\r7", "07\tA", "\0"] {
        assert!(ArticleNumber::new(invalid).is_none());
    }
}

fn check_mutations<const N: usize>(digits: [u8; N], form: fn([u8; N]) -> DecodedEan) {
    for index in 0..N {
        for digit in 0..=u8::MAX {
            if digit == digits[index] {
                continue;
            }
            let mut changed = digits;
            changed[index] = digit;
            let expected = if digit > 9 {
                GtinError::NonDigit
            } else {
                GtinError::CheckDigit
            };
            assert_eq!(
                Gtin::try_from(form(changed)),
                Err(expected),
                "width {N}, index {index}, replacement {digit}"
            );
        }
    }
}

#[test]
fn every_single_digit_substitution_is_rejected() {
    check_mutations(SMALL, DecodedEan::Ean8);
    check_mutations(LONG, DecodedEan::Ean13);
}

#[test]
fn large_weighted_sums_do_not_wrap() {
    let mut digits = [9; 13];
    digits[12] = 4;
    assert_eq!(
        Gtin::try_from(DecodedEan::Ean13(digits))
            .expect("valid synthetic check digit")
            .digits(),
        "9999999999994"
    );
}
