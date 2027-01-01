// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Final account closure across one trusted inventory and pairing snapshot.

use crate::device_grant::DeviceGrant;
use crate::inventory::Inventory;
use crate::pairing_pool::PairingPool;
use crate::scope::{AccountId, Decision};

/// Ends memberships, outstanding approvals and issued grants after administrator checks.
/// Supply every retained inventory and grant on this instance. Refusal changes no state.
pub fn close_access(
    account: AccountId,
    inventories: &mut [Inventory<'_>],
    pool: &mut PairingPool,
    grants: &mut [DeviceGrant],
    active: impl Fn(AccountId) -> bool,
) -> Decision {
    match Inventory::close_memberships(inventories, account, active) {
        Decision::Deny => Decision::Deny,
        Decision::Allow => {
            pool.retire_devices(account, grants);
            Decision::Allow
        }
    }
}
