// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Editable inventory numbers for distinct physical objects in one authorised snapshot.

use core::error::Error;
use core::fmt;
use std::collections::BTreeMap;

use crate::authority::{Generation, InstanceId};
use crate::lot_quantity::{LotQuantity, LotUnit, QuantityError};
use crate::lot_share::OriginId;
use crate::scope::{ArticleId, InventoryId, RecordId};
use crate::stock_lot::StockLot;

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

/// Why a piece could not become a numbered physical object.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum IndividualisationError {
    /// The new object cannot be registered in the selected inventory.
    Registration(NumberError),
    /// The chosen acquisition cannot supply one whole piece.
    Quantity(QuantityError),
}

impl fmt::Display for IndividualisationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Registration(error) => error.fmt(formatter),
            Self::Quantity(error) => error.fmt(formatter),
        }
    }
}

impl Error for IndividualisationError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Registration(error) => Some(error),
            Self::Quantity(error) => Some(error),
        }
    }
}

#[derive(Debug)]
struct PhysicalObject<'text> {
    article: ArticleId,
    number: InventoryNumber<'text>,
    origin: Option<OriginId>,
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
        self.check_new(key, number)?;
        self.insert(key, article, number, None);
        Ok(())
    }

    /// Converts one piece from the selected acquisition into a distinct object.
    /// The caller supplies an authorised snapshot and a fresh object identity.
    ///
    /// # Errors
    /// Leaves the stock and index unchanged on an invalid registration or withdrawal.
    pub fn individualise(
        &mut self,
        lot: &mut StockLot,
        origin: OriginId,
        object: RecordId,
        number: InventoryNumber<'text>,
    ) -> Result<ObjectKey, IndividualisationError> {
        let source = lot.key();
        let key = ObjectKey {
            instance: source.instance,
            inventory: source.inventory,
            generation: source.generation,
            object,
        };
        self.check_new(key, number)
            .map_err(IndividualisationError::Registration)?;
        let piece =
            LotQuantity::new(LotUnit::Piece, 1, 0).map_err(IndividualisationError::Quantity)?;
        lot.withdraw(origin, piece)
            .map_err(IndividualisationError::Quantity)?;
        self.insert(key, source.article, number, Some(origin));
        Ok(key)
    }

    fn check_new(&self, key: ObjectKey, number: InventoryNumber<'text>) -> Result<(), NumberError> {
        if !self.contains_scope(key) {
            return Err(NumberError::Unavailable);
        }
        if self.objects.contains_key(&key.object) {
            return Err(NumberError::DuplicateId);
        }
        if self.by_number.contains_key(&number) {
            return Err(NumberError::Occupied);
        }
        Ok(())
    }

    fn insert(
        &mut self,
        key: ObjectKey,
        article: ArticleId,
        number: InventoryNumber<'text>,
        origin: Option<OriginId>,
    ) {
        self.objects.insert(
            key.object,
            PhysicalObject {
                article,
                number,
                origin,
            },
        );
        self.by_number.insert(number, key.object);
    }

    /// Returns the acquisition retained from a lot in this snapshot, if any.
    #[must_use]
    pub fn origin(&self, key: ObjectKey) -> Option<OriginId> {
        self.get(key).and_then(|object| object.origin)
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
