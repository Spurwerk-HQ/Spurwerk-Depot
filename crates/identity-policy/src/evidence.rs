// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Opaque identifiers stand for values compared by the trusted evidence source.

use core::error::Error;
use core::fmt;

/// The trial cannot establish the required account or authority.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Refused;

impl fmt::Display for Refused {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("identity not confirmed")
    }
}

impl Error for Refused {}

/// A synthetic local account identifier.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct AccountId(pub u32);

/// An equality class of already compared e-mail addresses.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct AddressId(pub u32);

/// A distinct issuer identifier after exact matching.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Issuer(pub u32);

/// An issuer-local subject identifier after exact matching.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Subject(pub u32);

/// A local account with a verified address and a working local method.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LocalAccount {
    /// Depot owns the account identifier and its permissions.
    pub id: AccountId,
    /// An already verified local address.
    pub address: AddressId,
}

/// A provider identity under OIDC Core 1.0 §5.7.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Identity {
    /// The issuer that assigned the subject.
    pub issuer: Issuer,
    /// The subject within that issuer.
    pub subject: Subject,
}

/// Address evidence from the trusted verifier for the operation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Claim {
    /// No address was supplied.
    Missing,
    /// The address lacks positive verification.
    Unverified(AddressId),
    /// The verifier confirmed the address.
    Verified(AddressId),
}

/// A synthetic sign-in observation after protocol validation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Evidence {
    /// The provider selected when sign-in started.
    pub intended: Issuer,
    /// The validated issuer and subject.
    pub identity: Identity,
    /// Address evidence used only for new links.
    pub address: Claim,
}

/// A previously established method used for an explicit account change.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum ExistingMethod {
    /// A separately verified local sign-in on this account.
    Local(AccountId),
    /// A separately verified sign-in through an existing link.
    Linked(Identity),
}
