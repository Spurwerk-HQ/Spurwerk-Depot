// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Declarative mappings for a single-hook crane.

use std::collections::BTreeMap;

/// Operating context of a recorded control.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
#[non_exhaustive]
pub enum CraneMode {
    /// Travelling along the track.
    Travel,
    /// Working at the lifting site.
    Working,
}

/// Physical control named by the mapping.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
#[non_exhaustive]
pub enum CraneControl {
    /// Variable controller.
    Dial,
    /// Numbered function key.
    Key(u8),
}

/// Recorded effect of a control in a particular mode.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum CraneFunction {
    /// Movement along the track.
    Drive,
    /// Rotation of the superstructure.
    Slew,
    /// Upward movement of the hook.
    Raise,
    /// Downward movement of the hook.
    Lower,
    /// The control has explicitly been cleared.
    Unassigned,
    /// Assignment has yet to be established.
    Unknown,
}

impl CraneFunction {
    /// Identifies opposite motions of the same hook in the recorded exclusions.
    #[must_use]
    pub fn excludes(self, other: Self) -> bool {
        matches!(
            (self, other),
            (Self::Raise, Self::Lower) | (Self::Lower, Self::Raise)
        )
    }
}

/// One assignment in a factory or individual map.
#[derive(Clone, Copy, Debug)]
pub struct CraneBinding {
    /// Context in which the assignment applies.
    pub mode: CraneMode,
    /// Input being described.
    pub control: CraneControl,
    /// Effect or explicit absence of one.
    pub function: CraneFunction,
}

/// One layer of control descriptions with a unique entry per mode and input.
#[derive(Debug, Default)]
pub struct CraneMap {
    entries: BTreeMap<(CraneMode, CraneControl), CraneFunction>,
}

impl CraneMap {
    /// Rejects repeated mode and control pairs even if the functions agree.
    #[must_use]
    pub fn new(bindings: impl IntoIterator<Item = CraneBinding>) -> Option<Self> {
        let mut entries = BTreeMap::new();
        for binding in bindings {
            let key = (binding.mode, binding.control);
            if entries.insert(key, binding.function).is_some() {
                return None;
            }
        }
        Some(Self { entries })
    }

    /// Looks up this vehicle's description, inheriting only where the vehicle has no entry.
    #[must_use]
    pub fn resolve(&self, factory: &Self, mode: CraneMode, control: CraneControl) -> CraneFunction {
        let key = (mode, control);
        self.entries
            .get(&key)
            .or_else(|| factory.entries.get(&key))
            .copied()
            .unwrap_or(CraneFunction::Unknown)
    }
}
