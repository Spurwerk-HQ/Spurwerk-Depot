// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Exact record and field grants for the isolated inventory exchange trial.

use core::fmt::{self, Debug, Formatter};

use crate::authority::{Authority, Binding, Generation};
use crate::scope::{Decision, RecordId, SlotId};

/// Selected values classified by Depot before authorisation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Field {
    /// Display name.
    Name,
    /// Descriptive notes.
    Notes,
    /// Work recorded in a manual service entry.
    MaintenanceWork,
    /// Cost of a service entry.
    ServiceCost,
    /// Purchase price.
    Price,
    /// Purchase supplier.
    Dealer,
    /// Complete date of purchase.
    PurchaseDate,
    /// Terms of cover.
    WarrantyTerms,
    /// Additional period of cover.
    WarrantyExtension,
    /// Reference to proof of purchase.
    Receipt,
    /// Reference to proof of cover.
    WarrantyFile,
    /// Quantity held by Depot.
    Balance,
    /// Available quantity calculated by Depot.
    Availability,
    /// Exact storage position of an individual object.
    Location,
    /// Position and quantity of a lot at one authorised slot.
    Placement(SlotId),
    /// History of committed movements.
    MovementHistory,
    /// Address in use on the railway.
    OperatingAddress,
    /// Operational decoder settings.
    DecoderSnapshot,
    /// Measured opening on the actual layout.
    LayoutOpening,
}

/// Scope of a descriptive operation on a synthetic inventory object.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Intent {
    /// Request a field of an existing object.
    Read(RecordId),
    /// Supply a field on a new object.
    Create,
    /// Change or explicitly clear a field of an existing object.
    Edit(RecordId),
}

impl Field {
    fn supports(self, intent: Intent) -> bool {
        match self {
            Self::Name | Self::Notes | Self::MaintenanceWork => true,
            Self::ServiceCost
            | Self::Price
            | Self::Dealer
            | Self::PurchaseDate
            | Self::WarrantyTerms
            | Self::WarrantyExtension
            | Self::Receipt
            | Self::WarrantyFile
            | Self::Balance
            | Self::Availability
            | Self::Location
            | Self::Placement(_)
            | Self::MovementHistory => match intent {
                Intent::Read(_) => true,
                Intent::Edit(_) | Intent::Create => false,
            },
            Self::OperatingAddress | Self::DecoderSnapshot | Self::LayoutOpening => false,
        }
    }
}

/// One exact permission within a current pairing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FieldGrant {
    intent: Intent,
    field: Field,
}

impl FieldGrant {
    /// Names one field and operation without implying access to its siblings.
    #[must_use]
    pub fn new(intent: Intent, field: Field) -> Self {
        Self { intent, field }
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

/// Current member and installation permissions for one synthetic pairing.
#[derive(Debug)]
pub struct FieldPolicy<'a> {
    current: Authority,
    member: &'a [FieldGrant],
    installation: &'a [FieldGrant],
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
        }
    }

    /// Reads a permitted value once from the same trusted snapshot as the grants.
    pub fn read<T>(
        &self,
        binding: Binding,
        generation: Generation,
        record: RecordId,
        field: Field,
        lookup: impl FnOnce(RecordId, Field) -> T,
    ) -> Disclosure<T> {
        match self.check(binding, generation, Intent::Read(record), &[field]) {
            Decision::Allow => Disclosure::Visible(lookup(record, field)),
            Decision::Deny => Disclosure::Withheld,
        }
    }

    /// Checks one field for disclosure or all affected fields together for a change.
    /// The caller resolves the complete affected set, including cleared and replaced children.
    pub fn check(
        &self,
        binding: Binding,
        generation: Generation,
        intent: Intent,
        fields: &[Field],
    ) -> Decision {
        if !self.current.permits(binding)
            || self.current.generation != generation
            || fields.is_empty()
        {
            return Decision::Deny;
        }
        for &field in fields {
            let grant = FieldGrant::new(intent, field);
            if !field.supports(intent)
                || !self.member.contains(&grant)
                || !self.installation.contains(&grant)
            {
                return Decision::Deny;
            }
        }
        Decision::Allow
    }
}
