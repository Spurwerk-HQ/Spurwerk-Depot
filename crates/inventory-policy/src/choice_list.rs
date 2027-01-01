// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Local choices for a single authorised field in an inventory snapshot.

use core::error::Error;
use core::fmt;
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

use crate::authority::{Generation, InstanceId};
use crate::scope::{InventoryId, RecordId};

/// A custom field in one restore generation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ChoiceField {
    /// Depot hosting the field.
    pub instance: InstanceId,
    /// Inventory containing the field.
    pub inventory: InventoryId,
    /// Restore generation of the authorised snapshot.
    pub generation: Generation,
    /// Stable definition identity across renames.
    pub definition: RecordId,
}

/// A permanent option identifier within one field.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ChoiceId(pub u32);

/// An option reference independent of its display label.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ChoiceKey {
    /// Field to which the option belongs.
    pub field: ChoiceField,
    /// Stable option identifier.
    pub id: ChoiceId,
}

/// Number of choices accepted for a populated field.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ChoiceMode {
    /// Exactly one option.
    Single,
    /// One or more distinct options.
    Multiple,
}

/// Availability of an option shown on a record.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ChoiceState {
    /// Available for new selections.
    Active,
    /// Retained for earlier records only.
    Archived,
}

/// The current label and availability of a recorded choice.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Choice<'text> {
    /// Display text in the selected language.
    pub label: &'text str,
    /// Availability for new selections.
    pub state: ChoiceState,
}

impl fmt::Debug for Choice<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Choice(..)")
    }
}

/// Refusal to edit or use an option.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ChoiceError {
    /// Reference outside this field or option unavailable for this action.
    Unavailable,
    /// An identifier is repeated in a definition or selection.
    DuplicateId,
    /// A label is empty or contains control characters.
    InvalidLabel,
    /// The selection does not fit the field.
    Cardinality,
}

impl fmt::Display for ChoiceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Unavailable => "choice unavailable",
            Self::DuplicateId => "duplicate choice identifier",
            Self::InvalidLabel => "invalid choice label",
            Self::Cardinality => "invalid number of choices",
        })
    }
}

impl Error for ChoiceError {}

/// Choice metadata for an already authorised definition and language.
pub struct ChoiceList<'text> {
    field: ChoiceField,
    mode: ChoiceMode,
    options: BTreeMap<ChoiceId, Choice<'text>>,
}

impl fmt::Debug for ChoiceList<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ChoiceList(..)")
    }
}

impl<'text> ChoiceList<'text> {
    /// Starts an empty list in the given snapshot.
    #[must_use]
    pub const fn new(field: ChoiceField, mode: ChoiceMode) -> Self {
        Self {
            field,
            mode,
            options: BTreeMap::new(),
        }
    }

    /// Registers an option under a fresh identifier.
    ///
    /// # Errors
    /// Refuses invalid labels and reused identifiers.
    pub fn add(&mut self, id: ChoiceId, label: &'text str) -> Result<(), ChoiceError> {
        check_label(label)?;
        let Entry::Vacant(slot) = self.options.entry(id) else {
            return Err(ChoiceError::DuplicateId);
        };
        slot.insert(Choice {
            label,
            state: ChoiceState::Active,
        });
        Ok(())
    }

    /// Changes a label without changing recorded references.
    ///
    /// # Errors
    /// Refuses unknown options and invalid labels.
    pub fn rename(&mut self, key: ChoiceKey, label: &'text str) -> Result<(), ChoiceError> {
        check_label(label)?;
        self.option_mut(key)?.label = label;
        Ok(())
    }

    /// Retains recorded references and withdraws the option from new selections.
    ///
    /// # Errors
    /// Refuses identifiers absent from this field.
    pub fn archive(&mut self, key: ChoiceKey) -> Result<(), ChoiceError> {
        self.option_mut(key)?.state = ChoiceState::Archived;
        Ok(())
    }

    fn local_id(&self, key: ChoiceKey) -> Option<ChoiceId> {
        (key.field == self.field).then_some(key.id)
    }

    fn option_mut(&mut self, key: ChoiceKey) -> Result<&mut Choice<'text>, ChoiceError> {
        let id = self.local_id(key).ok_or(ChoiceError::Unavailable)?;
        self.options.get_mut(&id).ok_or(ChoiceError::Unavailable)
    }

    /// Resolves a recorded selection within the same field and snapshot.
    #[must_use]
    pub fn resolve(&self, key: ChoiceKey) -> Option<Choice<'text>> {
        self.options.get(&self.local_id(key)?).copied()
    }

    /// Checks a proposed default or a new selection against the current list.
    ///
    /// # Errors
    /// Refuses unavailable or repeated options and selections outside the field mode.
    pub fn check_new(&self, keys: &[ChoiceKey]) -> Result<(), ChoiceError> {
        match self.mode {
            ChoiceMode::Single if keys.len() != 1 => return Err(ChoiceError::Cardinality),
            ChoiceMode::Multiple if keys.is_empty() => return Err(ChoiceError::Cardinality),
            ChoiceMode::Single | ChoiceMode::Multiple => {}
        }
        for &key in keys {
            if self.resolve(key).map(|option| option.state) != Some(ChoiceState::Active) {
                return Err(ChoiceError::Unavailable);
            }
        }
        let mut selected = BTreeSet::new();
        if keys.len() > 1 && keys.iter().any(|key| !selected.insert(key.id)) {
            return Err(ChoiceError::DuplicateId);
        }
        Ok(())
    }
}

fn check_label(label: &str) -> Result<(), ChoiceError> {
    if label.trim().is_empty() || label.chars().any(char::is_control) {
        return Err(ChoiceError::InvalidLabel);
    }
    Ok(())
}
