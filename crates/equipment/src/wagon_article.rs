// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Minimal article details for the wagon rehearsal.

use crate::gtin::Gtin;
use crate::packaging::{self, ArticleNumber, ConfirmedIdentifier, IdentifierSource};
use crate::vehicle_dimensions::VehicleDimensions;

/// Categories supported by the passenger and freight examples.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum WagonCategory {
    /// A passenger coach.
    Coach,
    /// A goods wagon.
    Freight,
}

/// A named product variant, independent of any stock or inventory number.
#[derive(Clone, Debug)]
pub struct WagonArticle<'a> {
    designation: &'a str,
    category: WagonCategory,
    dimensions: VehicleDimensions,
    gtin: Option<ConfirmedIdentifier<Gtin>>,
    article_number: Option<ConfirmedIdentifier<ArticleNumber<'a>>>,
}

impl<'a> WagonArticle<'a> {
    /// Starts without catalogue measurements. Rejects blank names and control characters.
    #[must_use]
    pub fn new(designation: &'a str, category: WagonCategory) -> Option<Self> {
        if !packaging::valid_article_text(designation) {
            return None;
        }
        Some(Self {
            designation,
            category,
            dimensions: VehicleDimensions::default(),
            gtin: None,
            article_number: None,
        })
    }

    /// Records a checked trade item number after explicit confirmation.
    pub fn confirm_gtin(&mut self, number: Gtin, source: IdentifierSource) {
        self.gtin = Some(ConfirmedIdentifier { number, source });
    }

    /// Returns the confirmed number and its origin, if present.
    #[must_use]
    pub const fn gtin(&self) -> Option<&ConfirmedIdentifier<Gtin>> {
        self.gtin.as_ref()
    }

    /// Records a confirmed manufacturer number independently of the GTIN.
    pub fn confirm_article_number(&mut self, number: ArticleNumber<'a>, source: IdentifierSource) {
        self.article_number = Some(ConfirmedIdentifier { number, source });
    }

    /// Returns the manufacturer number and its origin, if present.
    #[must_use]
    pub const fn article_number(&self) -> Option<&ConfirmedIdentifier<ArticleNumber<'a>>> {
        self.article_number.as_ref()
    }

    /// Returns the unmodified article designation.
    #[must_use]
    pub const fn designation(&self) -> &'a str {
        self.designation
    }

    /// Returns the category independently of the display language.
    #[must_use]
    pub const fn category(&self) -> WagonCategory {
        self.category
    }

    /// Returns the catalogue measurements before individual overrides.
    #[must_use]
    pub const fn dimensions(&self) -> &VehicleDimensions {
        &self.dimensions
    }
}
