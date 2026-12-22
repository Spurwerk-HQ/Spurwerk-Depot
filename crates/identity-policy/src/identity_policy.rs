// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Decisions for the synthetic account-linking trial.

use core::error::Error;
use core::fmt;
use core::time::Duration;
use std::collections::{BTreeMap, BTreeSet};

use crate::evidence::{
    AccountId, AddressId, Claim, Evidence, ExistingMethod, Identity, Issuer, LocalAccount, Refused,
};
use crate::session_book::{Activity, SessionBook, SessionId, SessionLimits, SignInScope};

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

/// An unconfirmed proposal carrying no account access.
#[derive(Debug, Eq, PartialEq)]
pub struct Proposal {
    scope: SignInScope,
    account: AccountId,
    evidence: Evidence,
}

/// The local interpretation of one validated observation.
#[derive(Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Decision {
    /// No active local match is available.
    Denied,
    /// A matching verified address requires an existing sign-in method.
    Pending(Proposal),
    /// The existing issuer and subject link identifies an active account.
    Recognised(AccountId),
}

#[derive(Clone, Copy, Debug)]
enum Binding {
    Active(AccountId),
    Disabled,
}

/// A single in-memory trial with independently configured issuers.
#[derive(Debug)]
pub struct IdentityPolicy {
    issuers: BTreeSet<Issuer>,
    active: BTreeMap<AccountId, AddressId>,
    links: BTreeMap<Identity, Binding>,
    sessions: SessionBook,
}

impl IdentityPolicy {
    /// Starts with the supplied local accounts and no external links.
    ///
    /// # Errors
    ///
    /// Rejects a repeated account or address.
    pub fn new(issuers: &[Issuer], accounts: &[LocalAccount]) -> Result<Self, SetupError> {
        let mut active = BTreeMap::new();
        let mut addresses = BTreeSet::new();
        for account in accounts {
            if active.insert(account.id, account.address).is_some() {
                return Err(SetupError::DuplicateAccount);
            }
            if !addresses.insert(account.address) {
                return Err(SetupError::DuplicateAddress);
            }
        }
        Ok(Self {
            issuers: issuers.iter().copied().collect(),
            active,
            links: BTreeMap::new(),
            sessions: SessionBook::default(),
        })
    }

    pub(crate) fn scope(&self) -> &SignInScope {
        self.sessions.scope()
    }

    pub(crate) fn require_issuer(&self, issuer: Issuer) -> Result<(), Refused> {
        self.issuers.contains(&issuer).then_some(()).ok_or(Refused)
    }

    fn binding(&self, identity: Identity) -> Result<Option<AccountId>, Refused> {
        self.require_issuer(identity.issuer)?;
        match self.links.get(&identity) {
            None => Ok(None),
            Some(Binding::Active(id)) if self.active.contains_key(id) => Ok(Some(*id)),
            Some(Binding::Active(_) | Binding::Disabled) => Err(Refused),
        }
    }

    /// Resolves an independently verified method against the current account state.
    ///
    /// # Errors
    ///
    /// Refuses an unknown or suspended account, disabled issuer or inactive link.
    pub fn existing_account(&self, method: ExistingMethod) -> Result<AccountId, Refused> {
        match method {
            ExistingMethod::Local(id) => self.active.contains_key(&id).then_some(id).ok_or(Refused),
            ExistingMethod::Linked(identity) => self.binding(identity)?.ok_or(Refused),
        }
    }

    /// Checks the intended issuer and prior binding before considering the address.
    #[must_use]
    pub fn decide(&self, evidence: Evidence) -> Decision {
        if evidence.intended != evidence.identity.issuer {
            return Decision::Denied;
        }
        match self.binding(evidence.identity) {
            Err(Refused) => return Decision::Denied,
            Ok(Some(account)) => return Decision::Recognised(account),
            Ok(None) => {}
        }
        let Claim::Verified(address) = evidence.address else {
            return Decision::Denied;
        };
        let Some((&account, _)) = self.active.iter().find(|&(_, &known)| known == address) else {
            return Decision::Denied;
        };
        Decision::Pending(Proposal {
            scope: self.scope().clone(),
            account,
            evidence,
        })
    }

    /// Checks an existing method before adding a binding.
    ///
    /// # Errors
    ///
    /// Rejects stale proposals and mismatched methods.
    pub fn confirm(
        &mut self,
        proposal: Proposal,
        method: ExistingMethod,
    ) -> Result<AccountId, Refused> {
        let account = self.existing_account(method)?;
        let identity = proposal.evidence.identity;
        if account != proposal.account
            || self.decide(proposal.evidence) != Decision::Pending(proposal)
        {
            return Err(Refused);
        }
        self.links.insert(identity, Binding::Active(account));
        Ok(account)
    }

    /// Starts a new session after independent authentication of the supplied method.
    /// The caller identifies the replaced browser session within this policy.
    ///
    /// # Errors
    ///
    /// Rejects inactive methods, foreign or pre-restore markers, clock regression
    /// and exhausted ordinals.
    pub fn start_session(
        &mut self,
        method: ExistingMethod,
        previous: Option<&SessionId>,
        now: Duration,
        limits: SessionLimits,
    ) -> Result<SessionId, Refused> {
        let account = self.existing_account(method)?;
        self.sessions.start(account, method, previous, now, limits)
    }

    /// Resolves a browser session without conveying inventory permissions.
    /// Only a completed user action may be reported as confirmed.
    ///
    /// # Errors
    ///
    /// Rejects absent, expired or revoked sessions and clock regression.
    pub fn session_account(
        &mut self,
        id: &SessionId,
        now: Duration,
        activity: Activity,
    ) -> Result<AccountId, Refused> {
        self.sessions.account(id, now, activity)
    }

    /// Replaces a marker on privilege change without extending either deadline.
    ///
    /// # Errors
    ///
    /// Rejects inactive sessions, clock regression and exhausted ordinals.
    pub fn rotate_session(&mut self, id: &SessionId, now: Duration) -> Result<SessionId, Refused> {
        self.sessions.rotate(id, now)
    }

    /// Ends one session without revealing its previous state.
    pub fn end_session(&mut self, id: &SessionId) {
        self.sessions.end(id);
    }

    /// Invalidates all sessions, pending sign-ins and link proposals on restore.
    pub fn invalidate_on_restore(&mut self) {
        self.sessions.end_all();
    }

    /// Ends sessions and disables further recognition through a provider.
    pub fn disable_issuer(&mut self, issuer: Issuer) {
        self.issuers.remove(&issuer);
        self.sessions.retain(|_, method| match method {
            ExistingMethod::Local(_) => true,
            ExistingMethod::Linked(identity) => identity.issuer != issuer,
        });
    }

    /// Suspends a local account for the remainder of the trial.
    pub fn suspend(&mut self, account: AccountId) {
        self.active.remove(&account);
        self.sessions.retain(|id, _| id != account);
    }

    /// Disables one binding on the verified owner's request.
    ///
    /// # Errors
    ///
    /// Rejects missing bindings and methods from another account.
    pub fn disable_link(
        &mut self,
        identity: Identity,
        method: ExistingMethod,
    ) -> Result<(), Refused> {
        if self.binding(identity)? != Some(self.existing_account(method)?) {
            return Err(Refused);
        }
        self.links.insert(identity, Binding::Disabled);
        self.sessions
            .retain(|_, current| current != ExistingMethod::Linked(identity));
        Ok(())
    }
}
