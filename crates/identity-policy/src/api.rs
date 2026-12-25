// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Local identity decisions on synthetic identifiers.

pub use crate::accounts::SetupError;
pub use crate::evidence::{
    AccountId, AddressId, Claim, Evidence, ExistingMethod, Identity, Issuer, LocalAccount, Refused,
    Subject,
};
pub use crate::identity_policy::{Decision, IdentityPolicy, Proposal};
pub use crate::session_book::{SessionId, SessionLimits};
pub use crate::sign_in_attempt::{
    BrowserId, Callback, ClientId, CodeExchange, Endpoint, KeyMaterial, Nonce, ProviderProposal,
    Registration, SignInAttempt, SignInContext, SignInState, SigningKey, VerifiedSignIn,
};
