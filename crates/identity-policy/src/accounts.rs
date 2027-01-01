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

impl Revision {
    fn next(self) -> Result<Self, Refused> {
        self.0.checked_add(1).map(Self).ok_or(Refused)
    }
}

#[derive(Debug)]
enum Registration {
    Active {
        address: AddressId,
        revision: Revision,
    },
    Suspended {
        address: AddressId,
        revision: Revision,
    },
    Closed,
}

#[derive(Debug, Default)]
pub(crate) struct Accounts {
    owners: BTreeMap<AddressId, AccountId>,
    registrations: BTreeMap<AccountId, Registration>,
}

impl Accounts {
    pub(crate) fn new(accounts: &[LocalAccount]) -> Result<Self, SetupError> {
        let mut result = Self::default();
        for &account in accounts {
            result.register(account)?;
        }
        Ok(result)
    }

    pub(crate) fn register(&mut self, account: LocalAccount) -> Result<(), SetupError> {
        let LocalAccount { id, address } = account;
        if self.registrations.contains_key(&id) {
            return Err(SetupError::DuplicateAccount);
        }
        if self.owners.contains_key(&address) {
            return Err(SetupError::DuplicateAddress);
        }
        self.registrations.insert(
            id,
            Registration::Active {
                address,
                revision: Revision(0),
            },
        );
        self.owners.insert(address, id);
        Ok(())
    }

    pub(crate) fn is_active(&self, id: AccountId) -> bool {
        matches!(
            self.registrations.get(&id),
            Some(Registration::Active { .. })
        )
    }

    pub(crate) fn suspend(&mut self, id: AccountId) {
        if let Some(state) = self.registrations.get_mut(&id)
            && let Registration::Active { address, revision } = *state
        {
            *state = Registration::Suspended { address, revision };
        }
    }

    pub(crate) fn reactivate(&mut self, id: AccountId) -> Result<(), Refused> {
        let state = self.registrations.get_mut(&id).ok_or(Refused)?;
        let Registration::Suspended { address, revision } = *state else {
            return Err(Refused);
        };
        *state = Registration::Active {
            address,
            revision: revision.next()?,
        };
        Ok(())
    }

    pub(crate) fn reserved_address(&self, id: AccountId) -> Result<AddressId, Refused> {
        match self.registrations.get(&id) {
            Some(
                Registration::Active { address, .. } | Registration::Suspended { address, .. },
            ) => Ok(*address),
            Some(Registration::Closed) | None => Err(Refused),
        }
    }

    pub(crate) fn retire(&mut self, id: AccountId, reserved: AddressId) {
        self.owners.remove(&reserved);
        self.registrations.insert(id, Registration::Closed);
    }

    pub(crate) fn owner(&self, address: AddressId) -> Option<(AccountId, Revision)> {
        let id = *self.owners.get(&address)?;
        let Registration::Active { revision, .. } = self.registrations.get(&id)? else {
            return None;
        };
        Some((id, *revision))
    }

    pub(crate) fn change(&mut self, id: AccountId, address: AddressId) -> Result<(), Refused> {
        let Some(Registration::Active {
            address: current,
            revision,
        }) = self.registrations.get_mut(&id)
        else {
            return Err(Refused);
        };
        if *current == address {
            return Ok(());
        }
        if self.owners.contains_key(&address) {
            return Err(Refused);
        }
        *revision = revision.next()?;
        self.owners.remove(current);
        self.owners.insert(address, id);
        *current = address;
        Ok(())
    }
}
