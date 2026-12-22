// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Shared pairing and current permissions for synthetic T07–T09 decisions.

use crate::scope::{AccountId, Decision, InventoryId};

/// The public build name carries no authority.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum DeviceClient {
    /// Desktop build.
    Desktop,
    /// Local service operated through the console.
    Headless,
}

/// Depot instance in the synthetic trial.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct InstanceId(pub u32);

/// Client installation in the synthetic trial.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InstallationId(pub u32);

/// Revocable permission set in the synthetic trial.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GrantId(pub u32);

/// Inventory restore generation in the synthetic trial.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Generation(pub u32);

/// Scope of one independently revocable pairing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Binding {
    /// Confirmed service.
    pub instance: InstanceId,
    /// Selected inventory.
    pub inventory: InventoryId,
    /// User who authorised this pairing.
    pub account: AccountId,
    /// Installation holding the grant.
    pub installation: InstallationId,
    /// Grant issued to this installation.
    pub grant: GrantId,
}

/// Current evidence for the requested operation and access to its result.
#[derive(Clone, Copy, Debug)]
pub struct Authority {
    /// Authenticated caller and destination.
    pub binding: Binding,
    /// Current inventory generation.
    pub generation: Generation,
    /// Effective user rights, including field restrictions.
    pub member: Decision,
    /// Independent installation permission.
    pub installation: Decision,
}

impl Authority {
    pub(crate) fn permits(self, binding: Binding) -> bool {
        self.member == Decision::Allow
            && self.installation == Decision::Allow
            && self.binding == binding
    }
}
