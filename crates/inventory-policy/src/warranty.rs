// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Project read permissions for one warranty from the current record snapshot.

use core::fmt;

use crate::authority::{Binding, Generation};
use crate::field::{Field, Intent};
use crate::field_policy::{Disclosure, FieldPolicy};
use crate::scope::{Decision, RecordId, RecordRef};

/// A visible provider and the permitted optional fields of the same warranty.
/// An allowed field can still be absent from the source record.
#[non_exhaustive]
pub struct WarrantyOffer<'a> {
    /// Required, non-empty provider from the authorised record.
    pub provider: &'a str,
    /// Permission to read the start date.
    pub start: Decision,
    /// Permission to read the end date.
    pub end: Decision,
    /// Permission to read the original terms.
    pub terms: Decision,
    /// Permission to read extensions including their terms.
    pub extensions: Decision,
}

impl fmt::Debug for WarrantyOffer<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("WarrantyOffer(..)")
    }
}

impl FieldPolicy<'_> {
    /// Selects warranty fields before fetching any optional value for exchange.
    /// Use a validated provider and read allowed values only from this snapshot.
    pub fn read_warranty<'a>(
        &self,
        binding: Binding,
        generation: Generation,
        record: RecordRef,
        provider: impl FnOnce(RecordId) -> Option<&'a str>,
    ) -> Disclosure<WarrantyOffer<'a>> {
        let Disclosure::Visible(Some(name)) = self.read(
            binding,
            generation,
            record,
            Field::WarrantyProvider,
            |id, _| provider(id).filter(|name| !name.is_empty()),
        ) else {
            return Disclosure::Withheld;
        };
        let read = |field| self.check(binding, generation, Intent::Read(record.id), &[field]);
        Disclosure::Visible(WarrantyOffer {
            provider: name,
            start: read(Field::WarrantyStart),
            end: read(Field::WarrantyEnd),
            terms: read(Field::WarrantyTerms),
            extensions: read(Field::WarrantyExtension),
        })
    }
}
