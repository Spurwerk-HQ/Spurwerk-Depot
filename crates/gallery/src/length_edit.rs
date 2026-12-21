// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Exact edits shared by native form submissions and the isolated keyboard trial.

use spwk_depot_equipment::api::{DecimalMark, EntryError, Length, LengthError};

const FINE_UM: u32 = 100;
const COARSE_UM: u32 = 1_000;

#[derive(Clone, Copy)]
pub(super) enum Action {
    Check,
    Less,
    More,
    PageDown,
    PageUp,
}

impl Action {
    pub(super) fn apply(self, mark: DecimalMark, input: &str) -> Result<Length, EntryError> {
        let value = Length::parse_entry(input, mark)?;
        let range = EntryError::Length(LengthError::OutOfRange);
        let step = |amount| Length::from_micrometres(amount).ok_or(range);
        match self {
            Self::Check => Some(value),
            Self::Less => value.checked_sub(step(FINE_UM)?),
            Self::More => value.checked_add(step(FINE_UM)?),
            Self::PageDown => value.checked_sub(step(COARSE_UM)?),
            Self::PageUp => value.checked_add(step(COARSE_UM)?),
        }
        .ok_or(range)
    }
}

pub(super) fn millimetres(mark: DecimalMark, length: Length) -> String {
    let (whole, remaining) = length.millimetre_parts();
    if remaining == 0 {
        return whole.to_string();
    }
    let separator = mark.separator();
    let mut decimal = format!("{whole}{separator}{remaining:03}");
    decimal.truncate(decimal.trim_end_matches('0').len());
    decimal
}

#[derive(Clone, Copy)]
pub(super) enum Correction {
    Inexact,
    Divisor,
    Range,
    Limit,
    Syntax,
    Hint,
}

impl Correction {
    pub(super) fn for_error(error: EntryError) -> Self {
        match error {
            EntryError::Length(reason) => match reason {
                LengthError::Inexact => Self::Inexact,
                LengthError::ZeroDenominator => Self::Divisor,
                LengthError::OutOfRange => Self::Range,
                _ => Self::Hint,
            },
            EntryError::TooLong | EntryError::RatioLimit => Self::Limit,
            EntryError::Syntax => Self::Syntax,
            _ => Self::Hint,
        }
    }

    pub(super) const fn attribute(self) -> &'static str {
        match self {
            Self::Inexact => "data-inexact",
            Self::Divisor => "data-zero",
            Self::Range => "data-range",
            Self::Limit => "data-limit",
            Self::Syntax => "data-syntax",
            Self::Hint => "data-hint",
        }
    }
}
