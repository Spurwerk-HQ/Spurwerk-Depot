// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Exact record and field grants for the isolated inventory exchange trial.

use core::fmt::{self, Debug, Formatter};

use crate::authority::{Authority, Binding, Generation};
use crate::custom_field::{CustomDefinition, CustomField};
use crate::field::{Dimension, Field, FieldWrite, Intent};
use crate::scope::{Decision, RecordId, RecordKind, RecordRef};

/// One exact permission within a current pairing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum FieldGrant {
    /// Standard field on the named record or at creation.
    Standard {
        /// Operation and target.
        intent: Intent,
        /// Classified field.
        field: Field,
    },
    /// Access a location record, independently of any object's storage position.
    LocationRecord(RecordId),
    /// Read the definition with its current version and type.
    Definition(CustomField),
    /// Value permission that also requires a separate definition grant.
    Custom {
        /// Operation and target.
        intent: Intent,
        /// Versioned field.
        field: CustomField,
    },
}

impl FieldGrant {
    /// Names one field and operation without implying access to its siblings.
    #[must_use]
    pub fn new(intent: Intent, field: Field) -> Self {
        Self::Standard { intent, field }
    }
}

/// Distinguishes a concealed field from an authorised value, including an explicit clear.
#[non_exhaustive]
#[must_use]
pub enum Disclosure<T> {
    /// Omit this field without changing the recipient's copy.
    Withheld,
    /// The caller may disclose this value.
    Visible(T),
}

impl<T> Debug for Disclosure<T> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Withheld => formatter.write_str("Withheld"),
            Self::Visible(_) => formatter.write_str("Visible(..)"),
        }
    }
}

/// Identity of one record requested under a specific pairing and inventory generation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RecordRead {
    /// Scope of the authorised request.
    pub binding: Binding,
    /// Expected restore generation.
    pub generation: Generation,
    /// Kind and stable ID selected for this read.
    pub record: RecordRef,
}

impl RecordRead {
    /// Reads one field only if the resolved record still matches the request.
    /// Resolve the candidate and both grants from the same current inventory snapshot.
    pub fn read<T>(
        self,
        policy: &FieldPolicy<'_>,
        resolved: RecordRef,
        field: Field,
        lookup: impl FnOnce(RecordRef, Field) -> T,
    ) -> Disclosure<T> {
        if resolved != self.record {
            return Disclosure::Withheld;
        }
        policy.read(
            self.binding,
            self.generation,
            resolved,
            field,
            |_, granted| lookup(resolved, granted),
        )
    }
}

/// Current member and installation permissions for one synthetic pairing.
#[derive(Debug)]
pub struct FieldPolicy<'a> {
    current: Authority,
    member: &'a [FieldGrant],
    installation: &'a [FieldGrant],
    definitions: &'a [CustomDefinition],
}

impl<'a> FieldPolicy<'a> {
    /// Borrows both grant sets from the same trusted record and membership snapshot.
    #[must_use]
    pub fn new(
        current: Authority,
        member: &'a [FieldGrant],
        installation: &'a [FieldGrant],
    ) -> Self {
        Self {
            current,
            member,
            installation,
            definitions: &[],
        }
    }

    /// Resolves definition grants against declarations from this same trusted snapshot.
    #[must_use]
    pub fn with_definitions(mut self, definitions: &'a [CustomDefinition]) -> Self {
        self.definitions = definitions;
        self
    }

    pub(crate) fn definition(&self, id: RecordId) -> Option<&CustomDefinition> {
        let mut applicable = self.definitions.iter().filter(|d| d.field.definition == id);
        let definition = applicable.next()?;
        if applicable.next().is_some() || !self.granted(FieldGrant::Definition(definition.field)) {
            return None;
        }
        Some(definition)
    }

    pub(crate) fn permits_record(&self, record: RecordRef) -> bool {
        match record.kind {
            RecordKind::Location => self.granted(FieldGrant::LocationRecord(record.id)),
            RecordKind::Definition => self.definition(record.id).is_some(),
            RecordKind::Article | RecordKind::Object | RecordKind::Lot => true,
        }
    }

    pub(crate) fn permits(&self, binding: Binding, generation: Generation) -> bool {
        self.current.permits(binding) && self.current.generation == generation
    }

    pub(crate) fn granted(&self, grant: FieldGrant) -> bool {
        self.member.contains(&grant) && self.installation.contains(&grant)
    }

    pub(crate) fn permits_inherited(&self, intent: Intent, field: Field) -> bool {
        for group in Field::groups(intent) {
            if group.contains(&field) {
                return group.iter().all(|&child| self.permits_field(intent, child));
            }
        }
        self.permits_field(intent, field)
    }

    fn permits_field(&self, intent: Intent, field: Field) -> bool {
        field.supports(intent) && self.granted(FieldGrant::new(intent, field))
    }

    pub(crate) fn dimension_reader(
        &self,
        binding: Binding,
        generation: Generation,
        record: RecordRef,
    ) -> Option<Authority> {
        if !matches!(record.kind, RecordKind::Article | RecordKind::Object) {
            return None;
        }
        match self.check(
            binding,
            generation,
            Intent::Read(record.id),
            &Dimension::FIELDS,
        ) {
            Decision::Allow => Some(self.current),
            Decision::Deny => None,
        }
    }

    /// Reads a permitted value once, checking the record kind before lookup.
    /// Resolve the record and both grant sets from the same trusted snapshot.
    pub fn read<T>(
        &self,
        binding: Binding,
        generation: Generation,
        record: RecordRef,
        field: Field,
        lookup: impl FnOnce(RecordId, Field) -> T,
    ) -> Disclosure<T> {
        if !field.readable_on(record.kind) {
            return Disclosure::Withheld;
        }
        match self.check(binding, generation, Intent::Read(record.id), &[field]) {
            Decision::Allow if self.permits_record(record) => {
                Disclosure::Visible(lookup(record.id, field))
            }
            Decision::Allow | Decision::Deny => Disclosure::Withheld,
        }
    }

    /// Checks the target family and both grants for every affected standard field.
    /// Resolve edits and their permissions from the same trusted snapshot.
    pub fn write(
        &self,
        binding: Binding,
        generation: Generation,
        target: FieldWrite,
        fields: &[Field],
    ) -> Decision {
        if !fields.iter().all(|&field| target.accepts(field)) {
            return Decision::Deny;
        }
        self.check(binding, generation, target.intent(), fields)
    }

    /// Checks complete dimensions on every operation and complete technical rights on replacement.
    /// Checks grants only. Use `read` or `write` to enforce the resolved record kind.
    pub fn check(
        &self,
        binding: Binding,
        generation: Generation,
        intent: Intent,
        fields: &[Field],
    ) -> Decision {
        if !self.permits(binding, generation)
            || fields.is_empty()
            || !Field::complete_groups(fields, intent)
        {
            return Decision::Deny;
        }
        for &field in fields {
            if !self.permits_field(intent, field) {
                return Decision::Deny;
            }
        }
        Decision::Allow
    }
}
