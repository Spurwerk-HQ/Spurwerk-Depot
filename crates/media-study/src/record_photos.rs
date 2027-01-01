// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Photo roles and explicit cover selection within one inventory record.

use core::error::Error;
use core::fmt;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use crate::delivery::{AttachmentId, Reference};
use crate::study::InventoryId;

/// Subject of one photo reference, independent of the stored bytes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum PhotoRole {
    /// Photograph of the item.
    Item,
    /// Photograph of its packaging label.
    PackagingLabel,
}

/// Reason a requested photo change could not be applied.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum PhotoError {
    /// This reference already has a role on the record.
    AlreadyAttached,
    /// The reference is outside the inventory or unavailable on this record.
    Unavailable,
}

impl fmt::Display for PhotoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::AlreadyAttached => "photo already attached",
            Self::Unavailable => "photo unavailable",
        })
    }
}

impl Error for PhotoError {}

/// Metadata for one record whose attachment permissions the caller has checked.
#[derive(Debug)]
pub struct RecordPhotos {
    inventory: InventoryId,
    roles: BTreeMap<AttachmentId, PhotoRole>,
    cover: Option<Reference>,
}

impl RecordPhotos {
    /// Starts an empty collection in the given inventory.
    #[must_use]
    pub const fn new(inventory: InventoryId) -> Self {
        Self {
            inventory,
            roles: BTreeMap::new(),
            cover: None,
        }
    }

    /// Attaches a confirmed reference unless it is foreign or already present.
    ///
    /// # Errors
    /// Returns `AlreadyAttached` for duplicates and `Unavailable` for other inventories.
    pub fn attach(&mut self, reference: Reference, role: PhotoRole) -> Result<(), PhotoError> {
        if reference.inventory != self.inventory {
            return Err(PhotoError::Unavailable);
        }
        let Entry::Vacant(slot) = self.roles.entry(reference.attachment) else {
            return Err(PhotoError::AlreadyAttached);
        };
        slot.insert(role);
        Ok(())
    }

    /// Returns the role of a current reference on this record.
    #[must_use]
    pub fn role(&self, reference: Reference) -> Option<PhotoRole> {
        if reference.inventory != self.inventory {
            return None;
        }
        self.roles.get(&reference.attachment).copied()
    }

    /// Selects an attached photo and leaves the current selection intact on failure.
    ///
    /// # Errors
    /// Returns `Unavailable` for a missing or foreign reference.
    pub fn select_cover(&mut self, reference: Reference) -> Result<(), PhotoError> {
        if self.role(reference).is_none() {
            return Err(PhotoError::Unavailable);
        }
        self.cover = Some(reference);
        Ok(())
    }

    /// Returns the selected cover, if any.
    #[must_use]
    pub const fn cover(&self) -> Option<Reference> {
        self.cover
    }

    /// Removes an attached reference and clears the cover only if it pointed to that photo.
    ///
    /// # Errors
    /// Returns `Unavailable` for a missing or foreign reference.
    pub fn detach(&mut self, reference: Reference) -> Result<(), PhotoError> {
        if reference.inventory != self.inventory
            || self.roles.remove(&reference.attachment).is_none()
        {
            return Err(PhotoError::Unavailable);
        }
        if self.cover == Some(reference) {
            self.cover = None;
        }
        Ok(())
    }
}
