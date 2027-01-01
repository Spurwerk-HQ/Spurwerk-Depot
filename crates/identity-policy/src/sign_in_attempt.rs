// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Single-use provider returns, code exchanges and link confirmations.

use crate::evidence::{AccountId, Claim, Evidence, ExistingMethod, Identity, Issuer, Refused};
use crate::identity_policy::{Decision, IdentityPolicy, Proposal};
use crate::session_book::SignInScope;

/// An exact client identifier within an issuer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ClientId(pub u32);

/// An exact HTTPS address after independent validation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Endpoint(pub u32);

/// A synthetic browser context independent of an authenticated session.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BrowserId(pub u32);

/// An equality marker for the state returned to the browser.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SignInState(pub u32);

/// An equality marker for the nonce in a verified identity response.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Nonce(pub u32);

/// Trusted local settings for one provider in the fixture.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Registration {
    /// The configured issuer.
    pub issuer: Issuer,
    /// The registered Depot client.
    pub client: ClientId,
    /// The exact Depot return address.
    pub redirect: Endpoint,
    /// The permitted authorisation address.
    pub authorisation: Endpoint,
    /// The permitted code exchange address.
    pub token: Endpoint,
    /// The permitted signing key source.
    pub keys: Endpoint,
}

impl Registration {
    fn accepts(self, signer: SigningKey, trusted: &[SigningKey]) -> bool {
        signer.issuer == self.issuer && signer.source == self.keys && trusted.contains(&signer)
    }
}

/// Synthetic equality markers for one sign-in in one browser.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SignInContext {
    /// The browser initiating the sign-in.
    pub browser: BrowserId,
    /// The unique attempt within this fixture.
    pub state: SignInState,
}

/// Observations at the return address before any code exchange.
#[derive(Clone, Copy, Debug)]
pub struct Callback {
    /// The presenting browser and the returned state.
    pub context: SignInContext,
    /// The issuer identified in the authorisation response.
    pub issuer: Issuer,
    /// The address that received the response.
    pub redirect: Endpoint,
}

/// A fixture marker for the exact public key material, independent of its short label.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct KeyMaterial(pub u32);

/// An independently verified signing key and its provenance.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SigningKey {
    /// The issuer whose key set supplied the key.
    pub issuer: Issuer,
    /// The registered source of the trusted key set.
    pub source: Endpoint,
    /// The public key used for verification.
    pub material: KeyMaterial,
}

/// Synthetic verifier output after signature, audience and time checks.
#[derive(Clone, Copy, Debug)]
pub struct VerifiedSignIn {
    /// The key that verified this response.
    pub signer: SigningKey,
    /// The validated issuer and subject.
    pub identity: Identity,
    /// Address evidence for a potential link.
    pub address: Claim,
    /// The client for which the verifier accepted the response.
    pub client: ClientId,
    /// The nonce observed by the verifier.
    pub nonce: Nonce,
}

/// A single-use link proposal bound to one browser attempt, registration and signer.
#[derive(Debug, Eq, PartialEq)]
pub struct ProviderProposal {
    proposal: Proposal,
    context: SignInContext,
    registration: Registration,
    signer: SigningKey,
}

impl ProviderProposal {
    /// Links the identity after confirming this attempt through an existing method.
    /// Supply the confirmed context, settings and trusted keys independently of the proposal.
    ///
    /// # Errors
    ///
    /// Refuses a foreign attempt, changed registration, withdrawn key, stale proposal
    /// or mismatched method.
    pub fn confirm(
        self,
        policy: &mut IdentityPolicy,
        context: SignInContext,
        method: ExistingMethod,
        current: Registration,
        trusted: &[SigningKey],
    ) -> Result<AccountId, Refused> {
        if context != self.context
            || current != self.registration
            || !current.accepts(self.signer, trusted)
        {
            return Err(Refused);
        }
        policy.confirm(self.proposal, method)
    }
}

/// A browser return outstanding for one provider in a single policy fixture.
#[derive(Debug)]
pub struct SignInAttempt {
    exchange: CodeExchange,
}

/// A single accepted return awaiting verified identity evidence.
#[derive(Debug)]
pub struct CodeExchange {
    scope: SignInScope,
    context: SignInContext,
    provider: Registration,
    nonce: Nonce,
}

impl SignInAttempt {
    /// Binds fresh state and nonce markers to one locally configured provider.
    ///
    /// # Errors
    ///
    /// Refuses a disabled or unknown issuer.
    pub fn begin(
        policy: &IdentityPolicy,
        provider: Registration,
        context: SignInContext,
        nonce: Nonce,
    ) -> Result<Self, Refused> {
        policy.require_issuer(provider.issuer)?;
        Ok(Self {
            exchange: CodeExchange {
                context,
                scope: policy.scope().clone(),
                provider,
                nonce,
            },
        })
    }

    /// Consumes the attempt before allowing the simulated code exchange.
    /// Supply the current local registration independently of the callback.
    ///
    /// # Errors
    ///
    /// Refuses stale or foreign attempts, provider changes and mismatched returns.
    pub fn accept(
        self,
        policy: &IdentityPolicy,
        current: Registration,
        callback: Callback,
    ) -> Result<CodeExchange, Refused> {
        policy.require_issuer(current.issuer)?;
        if !self.exchange.matches(policy, current)
            || self.exchange.context != callback.context
            || current.issuer != callback.issuer
            || current.redirect != callback.redirect
        {
            return Err(Refused);
        }
        Ok(self.exchange)
    }
}

impl CodeExchange {
    fn matches(&self, policy: &IdentityPolicy, current: Registration) -> bool {
        &self.scope == policy.scope() && self.provider == current
    }

    /// Consumes the exchange and checks the binding before resolving a local account.
    /// Supply the current registration and trusted keys independently of the verifier output.
    #[must_use]
    pub fn finish(
        self,
        policy: &IdentityPolicy,
        current: Registration,
        trusted: &[SigningKey],
        verified: VerifiedSignIn,
    ) -> Decision<ProviderProposal> {
        if !self.matches(policy, current)
            || !current.accepts(verified.signer, trusted)
            || current.client != verified.client
            || self.nonce != verified.nonce
        {
            return Decision::Denied;
        }
        match policy.decide(Evidence {
            intended: self.provider.issuer,
            identity: verified.identity,
            address: verified.address,
        }) {
            Decision::Denied => Decision::Denied,
            Decision::Recognised(account) => Decision::Recognised(account),
            Decision::Pending(proposal) => Decision::Pending(ProviderProposal {
                proposal,
                context: self.context,
                registration: self.provider,
                signer: verified.signer,
            }),
        }
    }
}
