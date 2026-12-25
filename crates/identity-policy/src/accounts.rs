// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Unique address reservations for a single synthetic account snapshot.

use core::error::Error;
use core::fmt;
use std::collections::BTreeMap;

use crate::evidence::{AccountId, AddressId, LocalAccount, Refused};

/// An ambiguous local account snapshot.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum SetupError {
    /// An account appears twice.
    DuplicateAccount,
    /// Multiple local accounts claim the same verified address.
    DuplicateAddress,
}

impl fmt::Display for SetupError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::DuplicateAccount => "duplicate local account",
            Self::DuplicateAddress => "ambiguous verified address",
        })
    }
}

impl Error for SetupError {}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Revision(u64);

#[derive(Debug)]
struct Registration {
    address: AddressId,
    revision: Revision,
}

#[derive(Debug)]
pub(crate) struct Accounts {
    owners: BTreeMap<AddressId, AccountId>,
    active: BTreeMap<AccountId, Registration>,
}

impl Accounts {
    pub(crate) fn new(accounts: &[LocalAccount]) -> Result<Self, SetupError> {
        let mut active = BTreeMap::new();
        let mut owners = BTreeMap::new();
        for &LocalAccount { id, address } in accounts {
            let registration = Registration {
                address,
                revision: Revision(0),
            };
            if active.insert(id, registration).is_some() {
                return Err(SetupError::DuplicateAccount);
            }
            if owners.insert(address, id).is_some() {
                return Err(SetupError::DuplicateAddress);
            }
        }
        Ok(Self { owners, active })
    }

    pub(crate) fn is_active(&self, id: AccountId) -> bool {
        self.active.contains_key(&id)
    }

    pub(crate) fn suspend(&mut self, id: AccountId) {
        // Suspension preserves the reservation for the remainder of this snapshot.
        self.active.remove(&id);
    }

    pub(crate) fn owner(&self, address: AddressId) -> Option<(AccountId, Revision)> {
        let id = *self.owners.get(&address)?;
        Some((id, self.active.get(&id)?.revision))
    }

    pub(crate) fn change(&mut self, id: AccountId, address: AddressId) -> Result<(), Refused> {
        let current = self.active.get_mut(&id).ok_or(Refused)?;
        if current.address == address {
            return Ok(());
        }
        if self.owners.contains_key(&address) {
            return Err(Refused);
        }
        let revision = Revision(current.revision.0.checked_add(1).ok_or(Refused)?);
        self.owners.remove(&current.address);
        self.owners.insert(address, id);
        *current = Registration { address, revision };
        Ok(())
    }
}
