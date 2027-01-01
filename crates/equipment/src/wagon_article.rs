// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Minimal article details for the wagon rehearsal.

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
}

impl<'a> WagonArticle<'a> {
    /// Starts without catalogue measurements. Rejects blank names and control characters.
    #[must_use]
    pub fn new(designation: &'a str, category: WagonCategory) -> Option<Self> {
        if designation.trim().is_empty() || designation.chars().any(char::is_control) {
            return None;
        }
        Some(Self {
            designation,
            category,
            dimensions: VehicleDimensions::default(),
        })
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
