// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Request-time checks for the original delivery experiment.

use crate::study::InventoryId;

/// An immutable attachment version scoped to one object in a synthetic inventory.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct AttachmentId(pub u64);

/// A reference to a file, independent of any shared storage identity.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Reference {
    /// Inventory containing the record.
    pub inventory: InventoryId,
    /// Attachment version within that inventory.
    pub attachment: AttachmentId,
}

/// Local test entry point selected by the trusted caller.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Route {
    /// Website request for the current member.
    Website,
    /// API request restricted by a pairing as well as local membership.
    PairedApi,
}

/// A single permission checked against the exact reference.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Permission {
    /// Access to an attached photo.
    Photo,
    /// Download the complete file with its metadata.
    Original,
    /// Read a receipt image.
    Receipt,
    /// Read warranty evidence.
    WarrantyFile,
    /// Read an original containing restricted location data.
    Location,
}

/// Trusted classification of one original.
#[derive(Clone, Copy, Debug)]
pub struct Original<'a> {
    /// Version to which the restrictions belong.
    pub reference: Reference,
    /// Photo permission and any further restrictions on the attachment.
    pub required: &'a [Permission],
}

/// Independent upload and retrieval buffers for the synthetic trial.
#[derive(Clone, Copy)]
pub struct Evidence<'a> {
    /// Version returned by storage.
    pub reference: Reference,
    /// Complete original kept by the trial as a comparison oracle.
    pub expected: &'a [u8],
    /// Bytes recovered from the candidate or unchanged baseline.
    pub recovered: &'a [u8],
}

impl core::fmt::Debug for Evidence<'_> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_struct("Evidence")
            .field("reference", &self.reference)
            .finish_non_exhaustive()
    }
}

/// A local test double bound to one instance, authenticated member and optional device.
pub trait Access {
    /// Looks up the current attachment classification without reading file bytes.
    fn lookup(&self, reference: Reference) -> Option<Original<'_>>;

    /// Checks current membership, visibility and the specified right.
    fn member_allows(&self, reference: Reference, permission: Permission) -> bool;

    /// Checks the current pairing and its grant for this member and reference.
    fn pairing_allows(&self, reference: Reference, permission: Permission) -> bool;

    /// Returns both buffers for an authorised comparison, if available.
    fn read(&self, reference: Reference) -> Option<Evidence<'_>>;
}

/// Returns a complete, verified original or withholds it without disclosing its existence.
pub fn retrieve(store: &impl Access, route: Route, reference: Reference) -> Option<&[u8]> {
    let record = store.lookup(reference)?;
    if record.reference != reference || !record.required.contains(&Permission::Photo) {
        return None;
    }
    let mut permissions =
        core::iter::once(Permission::Original).chain(record.required.iter().copied());
    if !permissions.all(|permission| {
        store.member_allows(reference, permission)
            && match route {
                Route::Website => true,
                Route::PairedApi => store.pairing_allows(reference, permission),
            }
    }) {
        return None;
    }
    let bytes = store.read(reference)?;
    (bytes.reference == reference
        && !bytes.expected.is_empty()
        && bytes.recovered == bytes.expected)
        .then_some(bytes.recovered)
}
