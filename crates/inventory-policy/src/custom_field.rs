// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Identity and declared type of an already resolved custom value.

use crate::field::Field;
use crate::scope::RecordId;

/// A current definition applicable to the target, classified by Depot.
#[derive(Clone, Copy, Debug)]
pub struct CustomDefinition {
    /// Only this version and type may be used.
    pub field: CustomField,
    /// Additional field restriction determined by the inventory.
    pub inherits: Option<Field>,
}

/// Opaque synthetic revision of a definition.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DefinitionVersion(pub u32);

/// Kinds recognised in the isolated exchange trial.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ValueType {
    /// Descriptive text.
    Text,
    /// Exact decimal.
    Decimal,
    /// Calendar day.
    Date,
}

/// Identity of a value after independent type validation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CustomField {
    /// Definition record in the selected inventory.
    pub definition: RecordId,
    /// Revision understood by the caller.
    pub version: DefinitionVersion,
    /// Validated representation.
    pub kind: ValueType,
}
