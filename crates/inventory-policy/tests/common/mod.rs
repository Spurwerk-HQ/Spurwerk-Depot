// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Shared synthetic installation and membership for T07–T09.

use spwk_depot_inventory_policy::api::{
    AccountId, Authority, Binding, Decision, Generation, GrantId, InstallationId, InstanceId,
    InventoryId,
};

pub(super) const LINK: Binding = Binding {
    instance: InstanceId(1),
    inventory: InventoryId(2),
    account: AccountId(3),
    installation: InstallationId(4),
    grant: GrantId(5),
};
pub(super) const ACCESS: Authority = Authority {
    binding: LINK,
    generation: Generation(6),
    member: Decision::Allow,
    installation: Decision::Allow,
};

pub(super) fn other_grant() -> Binding {
    Binding {
        grant: GrantId(6),
        ..LINK
    }
}
