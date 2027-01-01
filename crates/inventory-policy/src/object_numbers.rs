// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Editable inventory numbers for distinct physical objects in one authorised snapshot.

use core::error::Error;
use core::fmt;
use std::collections::BTreeMap;

use crate::authority::{Generation, InstanceId};
use crate::scope::{ArticleId, InventoryId, RecordId};

/// A physical object resolved in a specific restore generation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ObjectKey {
    /// Depot instance hosting the inventory.
    pub instance: InstanceId,
    /// Inventory containing the object.
    pub inventory: InventoryId,
    /// Restore generation in which the lookup took place.
    pub generation: Generation,
    /// Permanent object identity independent of its label.
    pub object: RecordId,
}

/// An editable label compared as exact text within one inventory.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct InventoryNumber<'text>(&'text str);

impl<'text> InventoryNumber<'text> {
    /// Accepts non-empty text without controls or surrounding whitespace.
    #[must_use]
    pub fn new(text: &'text str) -> Option<Self> {
        (!text.is_empty() && text.trim() == text && !text.chars().any(char::is_control))
            .then_some(Self(text))
    }

    /// Returns the original spelling, including leading zeroes.
    #[must_use]
    pub const fn text(self) -> &'text str {
        self.0
    }
}

/// Why an object or number change could not be recorded.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum NumberError {
    /// Object missing or reference outside the snapshot.
    Unavailable,
    /// Another object already uses this number.
    Occupied,
    /// An existing identity cannot be assigned again.
    DuplicateId,
}

impl fmt::Display for NumberError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Unavailable => "object unavailable",
            Self::Occupied => "inventory number occupied",
            Self::DuplicateId => "object already registered",
        })
    }
}

impl Error for NumberError {}

#[derive(Debug)]
struct PhysicalObject<'text> {
    article: ArticleId,
    number: InventoryNumber<'text>,
}

/// Exact lookups for the complete object set of one trusted inventory snapshot.
#[derive(Debug)]
pub struct ObjectNumbers<'text> {
    instance: InstanceId,
    inventory: InventoryId,
    generation: Generation,
    objects: BTreeMap<RecordId, PhysicalObject<'text>>,
    by_number: BTreeMap<InventoryNumber<'text>, RecordId>,
}

impl<'text> ObjectNumbers<'text> {
    /// Starts an empty index for the selected inventory and restore generation.
    #[must_use]
    pub const fn new(instance: InstanceId, inventory: InventoryId, generation: Generation) -> Self {
        Self {
            instance,
            inventory,
            generation,
            objects: BTreeMap::new(),
            by_number: BTreeMap::new(),
        }
    }

    fn contains_scope(&self, key: ObjectKey) -> bool {
        key.instance == self.instance
            && key.inventory == self.inventory
            && key.generation == self.generation
    }

    /// Registers one object with an article already resolved in this inventory.
    ///
    /// # Errors
    /// Refuses foreign references, reused identities and occupied numbers.
    pub fn register(
        &mut self,
        key: ObjectKey,
        article: ArticleId,
        number: InventoryNumber<'text>,
    ) -> Result<(), NumberError> {
        if !self.contains_scope(key) {
            return Err(NumberError::Unavailable);
        }
        if self.objects.contains_key(&key.object) {
            return Err(NumberError::DuplicateId);
        }
        if self.by_number.contains_key(&number) {
            return Err(NumberError::Occupied);
        }
        self.objects
            .insert(key.object, PhysicalObject { article, number });
        self.by_number.insert(number, key.object);
        Ok(())
    }

    /// Changes the label without changing identity or article.
    ///
    /// # Errors
    /// Leaves the original number intact if the object is unavailable or the new number is taken.
    pub fn renumber(
        &mut self,
        key: ObjectKey,
        number: InventoryNumber<'text>,
    ) -> Result<(), NumberError> {
        if !self.contains_scope(key) {
            return Err(NumberError::Unavailable);
        }
        let object = self
            .objects
            .get_mut(&key.object)
            .ok_or(NumberError::Unavailable)?;
        if number == object.number {
            return Ok(());
        }
        if self.by_number.contains_key(&number) {
            return Err(NumberError::Occupied);
        }
        self.by_number.remove(&object.number);
        object.number = number;
        self.by_number.insert(number, key.object);
        Ok(())
    }

    /// Looks up a number only in the selected inventory.
    #[must_use]
    pub fn find(&self, number: InventoryNumber<'_>) -> Option<ObjectKey> {
        self.by_number.get(&number).map(|&object| ObjectKey {
            instance: self.instance,
            inventory: self.inventory,
            generation: self.generation,
            object,
        })
    }

    fn get(&self, key: ObjectKey) -> Option<&PhysicalObject<'text>> {
        if !self.contains_scope(key) {
            return None;
        }
        self.objects.get(&key.object)
    }

    /// Returns the current number if the object belongs to this snapshot.
    #[must_use]
    pub fn number(&self, key: ObjectKey) -> Option<InventoryNumber<'text>> {
        self.get(key).map(|object| object.number)
    }

    /// Returns the linked article if the object belongs to this snapshot.
    #[must_use]
    pub fn article(&self, key: ObjectKey) -> Option<ArticleId> {
        self.get(key).map(|object| object.article)
    }
}
