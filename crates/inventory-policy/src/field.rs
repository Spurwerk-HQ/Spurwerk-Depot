// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Inventory field classifications, supported directions and whole-group constraints.

use crate::scope::{RecordId, RecordKind, RecordRef, SlotId};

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
    /// Manufacturer of the model.
    Manufacturer,
    /// Catalogue number, including any leading zeroes.
    Number,
    /// Model variant.
    Variant,
    /// Provenance of the descriptive details.
    Source,
    /// Model category.
    Category,
    /// Reference to a separately authorised inventory article.
    ArticleReference,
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

/// Target of a generic field change in the current inventory snapshot.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum FieldWrite {
    /// Record family selected for creation.
    Create(RecordKind),
    /// Existing record resolved by Depot for replacement or clearing.
    Edit(RecordRef),
}

impl FieldWrite {
    pub(crate) fn intent(self) -> Intent {
        match self {
            Self::Create(_) => Intent::Create,
            Self::Edit(record) => Intent::Edit(record.id),
        }
    }

    pub(crate) fn kind(self) -> RecordKind {
        match self {
            Self::Create(kind) => kind,
            Self::Edit(record) => record.kind,
        }
    }

    pub(crate) fn accepts(self, field: Field) -> bool {
        let kind = self.kind();
        kind.permits_generic_write()
            && !(kind == RecordKind::Lot
                && matches!(field, Field::Dimension(_) | Field::Technical(_)))
    }
}

impl Field {
    pub(crate) fn readable_on(self, kind: RecordKind) -> bool {
        !matches!(self, Self::Placement(_)) || kind == RecordKind::Lot
    }

    pub(crate) fn groups(intent: Intent) -> &'static [&'static [Self]] {
        match intent {
            Intent::Create | Intent::Read(_) => &[&Dimension::FIELDS],
            Intent::Edit(_) => &[&Dimension::FIELDS, &Technical::FIELDS],
        }
    }

    pub(crate) fn complete_groups(fields: &[Self], intent: Intent) -> bool {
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

    pub(crate) fn supports(self, intent: Intent) -> bool {
        match self {
            Self::Name
            | Self::Manufacturer
            | Self::Number
            | Self::Variant
            | Self::Source
            | Self::Category
            | Self::ArticleReference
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
