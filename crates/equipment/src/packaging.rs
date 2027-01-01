// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Packaging numbers and their independent origins.

/// Origin of a confirmed packaging identifier.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum IdentifierSource {
    /// The user typed the identifier.
    Manual,
    /// The camera recognised a symbol.
    Camera,
    /// A keyboard reader supplied the value.
    KeyboardScanner,
}

/// A confirmed number together with the method used to enter it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConfirmedIdentifier<T> {
    /// The checked article number or GTIN.
    pub number: T,
    /// How the user supplied this particular value.
    pub source: IdentifierSource,
}

/// A manufacturer's catalogue number with the original spelling.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ArticleNumber<'a>(&'a str);

impl<'a> ArticleNumber<'a> {
    /// Accepts non-blank catalogue text without control characters.
    #[must_use]
    pub fn new(text: &'a str) -> Option<Self> {
        valid_article_text(text).then_some(Self(text))
    }

    /// Preserves punctuation, case, spacing and leading zeroes.
    #[must_use]
    pub const fn text(self) -> &'a str {
        self.0
    }
}

pub(super) fn valid_article_text(text: &str) -> bool {
    !text.trim().is_empty() && !text.chars().any(char::is_control)
}
