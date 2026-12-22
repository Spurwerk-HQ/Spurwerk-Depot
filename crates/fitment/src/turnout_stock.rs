// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! One synthetic inventory with a single servo position per turnout drive.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use spwk_depot_equipment::api::Measurement;
use spwk_depot_inventory_policy::api::{
    ArticleId, Decision, Description, DescriptionEdit, DescriptionHead, DescriptionReview,
    FieldPolicy, Generation, InstanceId, InventoryId, RecordId, RecordKind, Revision,
};

/// Catalogue contents independent of the current installation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ServoSupply {
    /// The original contents have not been established.
    Unknown,
    /// The drive was supplied without a servo.
    NoneIncluded,
    /// The package included the specified servo model.
    Included(ArticleId),
}

/// Descriptive and mechanical data for an owned turnout drive.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Drive<'a> {
    /// The projection available for descriptive edits.
    pub description: Description<'a>,
    /// Changes on both descriptive edits and physical changes.
    pub revision: Revision,
    /// Linear travel at model scale with its source.
    pub travel: Measurement,
    /// Servo models accepted by the drive.
    pub compatible: &'a [ArticleId],
    /// Original package contents.
    pub supply: ServoSupply,
}

/// One owned object identified separately from its catalogue article.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Part<'a> {
    /// A drive with one servo position.
    Drive(Drive<'a>),
    /// A separately tracked servo of the specified model.
    Servo(ArticleId),
    /// An accessory module offering a servo output.
    AccessoryOutput(ArticleId),
}

/// Result of a synthetic stock change.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[must_use]
pub enum Fitment {
    /// The change took effect once.
    Applied,
    /// No records changed.
    Refused,
}

/// Trusted local stock in one inventory and restore generation.
#[derive(Debug)]
pub struct TurnoutStock<'a> {
    instance: InstanceId,
    inventory: InventoryId,
    generation: Generation,
    parts: BTreeMap<RecordId, Part<'a>>,
    drive_by_servo: BTreeMap<RecordId, RecordId>,
}

impl<'a> TurnoutStock<'a> {
    /// Starts an empty trial with inventory-local record and article numbers.
    #[must_use]
    pub fn new(instance: InstanceId, inventory: InventoryId, generation: Generation) -> Self {
        Self {
            instance,
            inventory,
            generation,
            parts: BTreeMap::new(),
            drive_by_servo: BTreeMap::new(),
        }
    }

    /// Records a distinct owned object, refusing reused record numbers.
    pub fn register(&mut self, id: RecordId, part: Part<'a>) -> Fitment {
        let Entry::Vacant(slot) = self.parts.entry(id) else {
            return Fitment::Refused;
        };
        slot.insert(part);
        Fitment::Applied
    }

    /// Returns mechanical and descriptive data for a local drive.
    #[must_use]
    pub fn drive(&self, id: RecordId) -> Option<&Drive<'a>> {
        match self.parts.get(&id)? {
            Part::Drive(drive) => Some(drive),
            Part::Servo(_) | Part::AccessoryOutput(_) => None,
        }
    }

    /// Identifies the servo currently installed in a local drive.
    #[must_use]
    pub fn fitted(&self, drive: RecordId) -> Option<RecordId> {
        self.drive_by_servo
            .iter()
            .find_map(|(&servo, &host)| (host == drive).then_some(servo))
    }

    /// Counts distinct owned units of this model outside all drives.
    #[must_use]
    pub fn spares(&self, model: ArticleId) -> usize {
        self.parts
            .iter()
            .filter(|(id, part)| {
                **part == Part::Servo(model) && !self.drive_by_servo.contains_key(id)
            })
            .count()
    }

    /// Installs a free, compatible servo in an empty position.
    pub fn fit(&mut self, drive: RecordId, servo: RecordId) -> Fitment {
        let Some(Part::Servo(model)) = self.parts.get(&servo) else {
            return Fitment::Refused;
        };
        if !self
            .drive(drive)
            .is_some_and(|host| host.compatible.contains(model))
            || self.fitted(drive).is_some()
            || self.drive_by_servo.contains_key(&servo)
        {
            return Fitment::Refused;
        }
        if self.advance(drive).is_none() {
            return Fitment::Refused;
        }
        self.drive_by_servo.insert(servo, drive);
        Fitment::Applied
    }

    /// Releases the exact installed pair back to local stock.
    pub fn remove(&mut self, drive: RecordId, servo: RecordId) -> Fitment {
        if self.drive_by_servo.get(&servo) != Some(&drive) {
            return Fitment::Refused;
        }
        if self.advance(drive).is_none() {
            return Fitment::Refused;
        }
        self.drive_by_servo.remove(&servo);
        Fitment::Applied
    }

    /// Simulates an explicitly confirmed description edit against the matching snapshot.
    pub fn apply_description(
        &mut self,
        policy: &FieldPolicy<'_>,
        edit: DescriptionEdit<'a>,
    ) -> Fitment {
        if edit.binding.instance != self.instance
            || edit.binding.inventory != self.inventory
            || edit.generation != self.generation
        {
            return Fitment::Refused;
        }
        let review = edit.review(
            RecordKind::Object,
            policy,
            |id| match self.drive(id) {
                Some(drive) if drive.revision == edit.revision => DescriptionHead::Present {
                    revision: drive.revision,
                    values: drive.description,
                },
                Some(_) | None => DescriptionHead::Unavailable,
            },
            |values| {
                if values.name.trim().is_empty() {
                    Decision::Deny
                } else {
                    Decision::Allow
                }
            },
        );
        if !matches!(review, DescriptionReview::Propose { .. }) {
            return Fitment::Refused;
        }
        let Some(drive) = self.advance(edit.record) else {
            return Fitment::Refused;
        };
        drive.description = edit.local;
        Fitment::Applied
    }

    fn advance(&mut self, id: RecordId) -> Option<&mut Drive<'a>> {
        let Part::Drive(drive) = self.parts.get_mut(&id)? else {
            return None;
        };
        drive.revision = Revision(drive.revision.0.checked_add(1)?);
        Some(drive)
    }
}
