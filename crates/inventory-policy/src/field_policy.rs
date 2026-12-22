// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Exact record and field grants for the isolated inventory exchange trial.

use core::fmt::{self, Debug, Formatter};

use crate::authority::{Authority, Binding, Generation};
use crate::custom_field::CustomField;
use crate::scope::{Decision, RecordId, SlotId};

/// One complete part of an article or individual vehicle's measurement group.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Dimension {
    /// Fitting and measuring point at the first end.
    EndA,
    /// Fitting and measuring point at the second end.
    EndB,
    /// Length over buffers.
    OverBuffers,
    /// Length over couplings.
    OverCouplings,
    /// Maximum width.
    MaximumWidth,
    /// Height with pantographs down.
    Lowered,
    /// Contact wire, working and extended heights for every configuration.
    Raised,
    /// Required clearances, margins and sections for every configuration.
    Openings,
}

impl Dimension {
    /// Fields required together for a complete measurement read, clear or replacement.
    pub const FIELDS: [Field; 8] = [
        Field::Dimension(Self::EndA),
        Field::Dimension(Self::EndB),
        Field::Dimension(Self::OverBuffers),
        Field::Dimension(Self::OverCouplings),
        Field::Dimension(Self::MaximumWidth),
        Field::Dimension(Self::Lowered),
        Field::Dimension(Self::Raised),
        Field::Dimension(Self::Openings),
    ];
}

/// One descriptive child of the technical equipment group.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Technical {
    /// The vehicle or item represented by the model.
    Prototype,
    /// Railway or operator.
    Railway,
    /// Catalogue era.
    Era,
    /// Vehicle class.
    Class,
    /// Running number as printed.
    RunningNumber,
    /// Model scale.
    Scale,
    /// Nominal size designation.
    NominalSize,
    /// Track gauge.
    Gauge,
    /// Applicable system.
    System,
    /// Stated minimum radius.
    MinimumRadius,
    /// Model mass.
    Mass,
    /// Electrical current.
    Current,
    /// Axle description.
    Axles,
    /// Bogie description.
    Bogies,
    /// Traction tyre description.
    TractionTyres,
    /// Traction description.
    Traction,
    /// Wheelset characteristics.
    Wheelsets,
    /// Declared standards.
    Standards,
    /// Pantograph drive status.
    PantographDrive,
    /// Descriptive functions.
    Functions,
    /// Supported protocol names.
    Protocols,
    /// One descriptive mobile decoder.
    MobileDecoder,
}

impl Technical {
    /// All affected fields when replacing or clearing technical equipment.
    pub const FIELDS: [Field; 22] = [
        Field::Technical(Self::Prototype),
        Field::Technical(Self::Railway),
        Field::Technical(Self::Era),
        Field::Technical(Self::Class),
        Field::Technical(Self::RunningNumber),
        Field::Technical(Self::Scale),
        Field::Technical(Self::NominalSize),
        Field::Technical(Self::Gauge),
        Field::Technical(Self::System),
        Field::Technical(Self::MinimumRadius),
        Field::Technical(Self::Mass),
        Field::Technical(Self::Current),
        Field::Technical(Self::Axles),
        Field::Technical(Self::Bogies),
        Field::Technical(Self::TractionTyres),
        Field::Technical(Self::Traction),
        Field::Technical(Self::Wheelsets),
        Field::Technical(Self::Standards),
        Field::Technical(Self::PantographDrive),
        Field::Technical(Self::Functions),
        Field::Technical(Self::Protocols),
        Field::Technical(Self::MobileDecoder),
    ];
}

/// Selected values classified by Depot before authorisation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Field {
    /// Display name.
    Name,
    /// Descriptive notes.
    Notes,
    /// Exact measurement permission within a complete group.
    Dimension(Dimension),
    /// A descriptive equipment value, excluding operational data.
    Technical(Technical),
    /// Work recorded in a manual service entry.
    MaintenanceWork,
    /// Cost of a service entry.
    ServiceCost,
    /// Purchase price.
    Price,
    /// Discount on the purchase.
    Discount,
    /// Shipping charge.
    Shipping,
    /// Quantity originally bought.
    PurchaseQuantity,
    /// Supplier reference for the purchase.
    PurchaseReference,
    /// Purchase supplier.
    Dealer,
    /// Complete date of purchase.
    PurchaseDate,
    /// Provider required to offer a warranty.
    WarrantyProvider,
    /// First day of cover.
    WarrantyStart,
    /// Last day of cover.
    WarrantyEnd,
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
    fn groups(intent: Intent) -> &'static [&'static [Self]] {
        match intent {
            Intent::Create | Intent::Read(_) => &[&Dimension::FIELDS],
            Intent::Edit(_) => &[&Dimension::FIELDS, &Technical::FIELDS],
        }
    }

    fn complete_groups(fields: &[Self], intent: Intent) -> bool {
        for group in Self::groups(intent) {
            let count = fields.iter().filter(|field| group.contains(field)).count();
            if count > 0
                && (count != group.len() || !group.iter().all(|field| fields.contains(field)))
            {
                return false;
            }
        }
        true
    }

    fn supports(self, intent: Intent) -> bool {
        match self {
            Self::Name
            | Self::Notes
            | Self::Dimension(_)
            | Self::Technical(_)
            | Self::MaintenanceWork => true,
            Self::ServiceCost
            | Self::Price
            | Self::Discount
            | Self::Shipping
            | Self::PurchaseQuantity
            | Self::PurchaseReference
            | Self::Dealer
            | Self::PurchaseDate
            | Self::WarrantyProvider
            | Self::WarrantyStart
            | Self::WarrantyEnd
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
#[non_exhaustive]
pub enum FieldGrant {
    /// Standard field on the named record or at creation.
    Standard {
        /// Operation and target.
        intent: Intent,
        /// Classified field.
        field: Field,
    },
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
        record: RecordId,
    ) -> Option<Authority> {
        match self.check(
            binding,
            generation,
            Intent::Read(record),
            &Dimension::FIELDS,
        ) {
            Decision::Allow => Some(self.current),
            Decision::Deny => None,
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

    /// Checks complete dimensions on every operation and complete technical rights on replacement.
    /// The caller resolves the complete affected set, including cleared and replaced children.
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
