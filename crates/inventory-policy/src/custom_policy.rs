// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Custom values in a trusted, record-specific permissions snapshot.

use crate::authority::{Binding, Generation};
use crate::custom_field::{CustomDefinition, CustomField};
use crate::field::{FieldWrite, Intent};
use crate::field_policy::{Disclosure, FieldGrant, FieldPolicy};
use crate::scope::{Decision, RecordId, RecordKind, RecordRef};

const MAX_CUSTOM_VALUES: usize = 32;

/// Complete affected groups for a proposed write, excluding omitted patches.
/// Stored fields come from the server snapshot, including concealed values.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub enum CustomChange<'a> {
    /// Supply values on a new inventory record.
    Create {
        /// Requested record family.
        kind: RecordKind,
        /// Complete initial values.
        proposed: &'a [CustomField],
    },
    /// Replace all values of an existing record.
    Replace {
        /// Inventory record being edited.
        record: RecordRef,
        /// Values before the edit.
        stored: &'a [CustomField],
        /// Complete replacement.
        proposed: &'a [CustomField],
    },
    /// Remove all values of an existing record.
    Clear {
        /// Inventory record being edited.
        record: RecordRef,
        /// Values before the clear.
        stored: &'a [CustomField],
    },
}

impl CustomChange<'_> {
    fn target(&self) -> FieldWrite {
        match self {
            Self::Create { kind, .. } => FieldWrite::Create(*kind),
            Self::Replace { record, .. } | Self::Clear { record, .. } => FieldWrite::Edit(*record),
        }
    }
}

/// Paired access to resolved custom values in a single inventory snapshot.
#[derive(Debug)]
pub struct CustomPolicy<'a> {
    rights: FieldPolicy<'a>,
}

impl<'a> CustomPolicy<'a> {
    /// Uses the current applicable definitions from the same snapshot as the grants.
    #[must_use]
    pub fn new(rights: FieldPolicy<'a>, definitions: &'a [CustomDefinition]) -> Self {
        Self {
            rights: rights.with_definitions(definitions),
        }
    }

    /// Discloses the current version and type of one authorised definition.
    /// A missing or ambiguous definition is withheld and never implies a clear.
    pub fn read_definition(
        &self,
        binding: Binding,
        generation: Generation,
        record: RecordRef,
    ) -> Disclosure<CustomField> {
        if record.kind != RecordKind::Definition || !self.rights.permits(binding, generation) {
            return Disclosure::Withheld;
        }
        match self.rights.definition(record.id) {
            Some(definition) => Disclosure::Visible(definition.field),
            None => Disclosure::Withheld,
        }
    }

    /// Calls the value lookup only after checking definition, value and inherited rights.
    pub fn read<T>(
        &self,
        binding: Binding,
        generation: Generation,
        record: RecordRef,
        field: CustomField,
        lookup: impl FnOnce(RecordId, CustomField) -> T,
    ) -> Disclosure<T> {
        if !self.rights.permits(binding, generation) || !self.rights.permits_record(record) {
            return Disclosure::Withheld;
        }
        let Some(definition) = self.authorised(Intent::Read(record.id), field) else {
            return Disclosure::Withheld;
        };
        if definition
            .inherits
            .is_some_and(|field| !field.readable_on(record.kind))
        {
            return Disclosure::Withheld;
        }
        Disclosure::Visible(lookup(record.id, field))
    }

    /// Checks the entire decoded write, including values removed by replacement.
    pub fn change(
        &self,
        binding: Binding,
        generation: Generation,
        change: CustomChange<'_>,
    ) -> Decision {
        let target = change.target();
        if !self.rights.permits(binding, generation) || !target.kind().permits_generic_write() {
            return Decision::Deny;
        }
        let allowed = match change {
            CustomChange::Create { proposed, .. } => self.can_write(target, proposed),
            CustomChange::Replace {
                stored, proposed, ..
            } => {
                self.can_write(target, proposed)
                    && (stored.is_empty() || self.can_write(target, stored))
            }
            CustomChange::Clear { stored, .. } => self.can_write(target, stored),
        };
        if allowed {
            Decision::Allow
        } else {
            Decision::Deny
        }
    }

    fn can_write(&self, target: FieldWrite, fields: &[CustomField]) -> bool {
        (1..=MAX_CUSTOM_VALUES).contains(&fields.len())
            && fields.iter().all(|&field| {
                self.authorised(target.intent(), field)
                    .is_some_and(|definition| {
                        definition
                            .inherits
                            .is_none_or(|inherited| target.accepts(inherited))
                    })
            })
    }

    fn authorised(&self, intent: Intent, field: CustomField) -> Option<&CustomDefinition> {
        if !self.rights.granted(FieldGrant::Custom { intent, field }) {
            return None;
        }
        let definition = self.rights.definition(field.definition)?;
        if definition.field != field
            || definition
                .inherits
                .is_some_and(|restriction| !self.rights.permits_inherited(intent, restriction))
        {
            return None;
        }
        Some(definition)
    }
}
