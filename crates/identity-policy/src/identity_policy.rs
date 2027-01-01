// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Decisions for the synthetic account-linking trial.

use core::time::Duration;
use std::collections::{BTreeMap, BTreeSet};

use crate::accounts::{Accounts, Revision, SetupError};
use crate::evidence::{
    AccountId, Claim, Evidence, ExistingMethod, Identity, Issuer, LocalAccount, Refused,
};
use crate::session_book::{SessionBook, SessionId, SessionLimits, SignInScope};

/// An unconfirmed proposal carrying no account access.
#[derive(Debug, Eq, PartialEq)]
pub struct Proposal {
    scope: SignInScope,
    account: AccountId,
    revision: Revision,
    evidence: Evidence,
}

/// The local interpretation of one validated observation.
#[derive(Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Decision<P = Proposal> {
    /// No active local match is available.
    Denied,
    /// A matching verified address requires an existing sign-in method.
    Pending(P),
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
    accounts: Accounts,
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
        Ok(Self {
            issuers: issuers.iter().copied().collect(),
            accounts: Accounts::new(accounts)?,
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
            Some(Binding::Active(id)) if self.accounts.is_active(*id) => Ok(Some(*id)),
            Some(Binding::Active(_) | Binding::Disabled) => Err(Refused),
        }
    }

    /// Resolves an independently verified method against the current account state.
    ///
    /// # Errors
    ///
    /// Refuses unknown, suspended or closed accounts, disabled issuers and inactive links.
    pub fn existing_account(&self, method: ExistingMethod) -> Result<AccountId, Refused> {
        match method {
            ExistingMethod::Local(id) => self.accounts.is_active(id).then_some(id).ok_or(Refused),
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
        let Some((account, revision)) = self.accounts.owner(address) else {
            return Decision::Denied;
        };
        Decision::Pending(Proposal {
            scope: self.scope().clone(),
            account,
            revision,
            evidence,
        })
    }

    /// Applies an independently verified local address after separate authentication.
    ///
    /// # Errors
    ///
    /// Refuses inactive or mismatched methods, unverified or occupied addresses and
    /// exhausted revisions.
    pub fn change_address(
        &mut self,
        account: AccountId,
        method: ExistingMethod,
        verified: Claim,
    ) -> Result<(), Refused> {
        let Claim::Verified(address) = verified else {
            return Err(Refused);
        };
        if self.existing_account(method)? != account {
            return Err(Refused);
        }
        self.accounts.change(account, address)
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

    /// Resolves the account without extending the session or granting inventory rights.
    ///
    /// # Errors
    ///
    /// Rejects absent, expired or revoked sessions and clock regression.
    pub fn session_account(&mut self, id: &SessionId, now: Duration) -> Result<AccountId, Refused> {
        self.sessions.account(id, now)
    }

    /// Runs one explicit user action on a live session and refreshes inactivity on success.
    /// The action must check permissions at the same time and return `Err(Refused)` on denial.
    ///
    /// # Errors
    ///
    /// Rejects invalid sessions before dispatch and propagates an action refusal.
    pub fn confirm_action<T>(
        &mut self,
        id: &SessionId,
        now: Duration,
        action: impl FnOnce(AccountId) -> Result<T, Refused>,
    ) -> Result<T, Refused> {
        self.sessions.confirm_action(id, now, action)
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

    /// Adds an independently verified local account with a fresh identifier.
    ///
    /// # Errors
    /// Rejects reused account identifiers and addresses reserved by active or suspended accounts.
    pub fn register_account(&mut self, account: LocalAccount) -> Result<(), SetupError> {
        self.accounts.register(account)
    }

    /// Finalises an independently authorised closure against the complete administrator roster.
    /// Apply membership and device changes atomically.
    ///
    /// # Errors
    /// Refuses unknown or closed accounts, loss of the last active administrator
    /// and any refusal from the inventory operation.
    pub fn close_account(
        &mut self,
        account: AccountId,
        administrators: &[AccountId],
        close_access: impl FnOnce(&Self, AccountId) -> Result<(), Refused>,
    ) -> Result<(), Refused> {
        let address = self.accounts.reserved_address(account)?;
        self.require_other_administrator(account, administrators)?;
        close_access(self, account)?;
        self.accounts.retire(account, address);
        self.sessions.retain(|id, _| id != account);
        for link in self.links.values_mut() {
            if matches!(*link, Binding::Active(id) if id == account) {
                *link = Binding::Disabled;
            }
        }
        Ok(())
    }

    fn require_other_administrator(
        &self,
        account: AccountId,
        administrators: &[AccountId],
    ) -> Result<(), Refused> {
        administrators
            .iter()
            .any(|&id| id != account && self.accounts.is_active(id))
            .then_some(())
            .ok_or(Refused)
    }

    /// Blocks sign-in and ends sessions while retaining the verified address.
    /// Independently authorise suspension of the active account.
    /// Supply all administrators and check every retained inventory for another active owner.
    ///
    /// # Errors
    ///
    /// Refuses inactive accounts, loss of the last administrator and any ownership refusal.
    pub fn suspend(
        &mut self,
        account: AccountId,
        administrators: &[AccountId],
        check_owners: impl FnOnce(&Self, AccountId) -> Result<(), Refused>,
    ) -> Result<(), Refused> {
        if !self.accounts.is_active(account) {
            return Err(Refused);
        }
        self.require_other_administrator(account, administrators)?;
        check_owners(self, account)?;
        self.accounts.suspend(account);
        self.sessions.retain(|id, _| id != account);
        Ok(())
    }

    /// Restores sign-in after independent authorisation without restoring sessions.
    /// The caller must discard outstanding provider exchanges and require fresh authentication.
    ///
    /// # Errors
    ///
    /// Refuses accounts outside suspension and exhausted revisions.
    pub fn reactivate(&mut self, account: AccountId) -> Result<(), Refused> {
        self.accounts.reactivate(account)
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
