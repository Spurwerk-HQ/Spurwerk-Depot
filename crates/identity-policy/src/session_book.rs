// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Serial browser session decisions on one monotonic fixture clock.

use core::fmt;
use core::time::Duration;
use std::collections::BTreeMap;
use std::sync::Arc;

use crate::evidence::{AccountId, ExistingMethod, Refused};

/// Shared allocation identity keeps outstanding sign-ins bound to one policy until restore.
#[derive(Clone, Debug, Default)]
pub(crate) struct SignInScope(Arc<()>);

impl PartialEq for SignInScope {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for SignInScope {}

/// An opaque ordinal within one synthetic policy, unsuitable as a credential.
#[derive(Eq, PartialEq)]
pub struct SessionId {
    scope: SignInScope,
    ordinal: u64,
}

impl fmt::Debug for SessionId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SessionId(omitted)")
    }
}

/// Server-side classification of a request after authorisation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Activity {
    /// A confirmed user action resets inactivity.
    Confirmed,
    /// An automatic request leaves the inactivity deadline unchanged.
    Background,
}

/// Two exclusive expiry limits for the lifetime of a sign-in.
#[derive(Clone, Copy, Debug)]
pub struct SessionLimits {
    idle: Duration,
    absolute: Duration,
}

impl SessionLimits {
    /// Browser sign-in expires after one idle hour or twelve hours in total.
    pub const BROWSER: Self = Self {
        idle: Duration::from_mins(60),
        absolute: Duration::from_hours(12),
    };

    /// Returns no policy if either window is empty.
    #[must_use]
    pub const fn new(idle: Duration, absolute: Duration) -> Option<Self> {
        if idle.is_zero() || absolute.is_zero() {
            return None;
        }
        Some(Self { idle, absolute })
    }
}

struct Session {
    account: AccountId,
    method: ExistingMethod,
    started: Duration,
    last_action: Duration,
    limits: SessionLimits,
}

impl Session {
    fn live(&self, now: Duration) -> bool {
        now.checked_sub(self.started)
            .is_some_and(|age| age < self.limits.absolute)
            && now
                .checked_sub(self.last_action)
                .is_some_and(|age| age < self.limits.idle)
    }
}

/// One in-memory collection of active methods and their expiry windows.
#[derive(Default)]
pub(crate) struct SessionBook {
    scope: SignInScope,
    entries: BTreeMap<u64, Session>,
    observed: Duration,
    issued: u64,
}

impl fmt::Debug for SessionBook {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SessionBook")
            .finish_non_exhaustive()
    }
}

impl SessionBook {
    pub(crate) fn scope(&self) -> &SignInScope {
        &self.scope
    }

    fn ordinal(&self, id: &SessionId) -> Result<u64, Refused> {
        (id.scope == self.scope)
            .then_some(id.ordinal)
            .ok_or(Refused)
    }

    fn advance(&mut self, now: Duration) -> Result<(), Refused> {
        if now < self.observed {
            return Err(Refused);
        }
        self.observed = now;
        Ok(())
    }

    fn issue(&mut self, session: Session) -> Result<SessionId, Refused> {
        self.issued = self.issued.checked_add(1).ok_or(Refused)?;
        self.entries.insert(self.issued, session);
        Ok(SessionId {
            scope: self.scope.clone(),
            ordinal: self.issued,
        })
    }

    pub(crate) fn start(
        &mut self,
        account: AccountId,
        method: ExistingMethod,
        previous: Option<&SessionId>,
        now: Duration,
        limits: SessionLimits,
    ) -> Result<SessionId, Refused> {
        let previous = previous.map(|id| self.ordinal(id)).transpose()?;
        self.advance(now)?;
        self.entries.retain(|_, session| session.live(now));
        let id = self.issue(Session {
            account,
            method,
            started: now,
            last_action: now,
            limits,
        })?;
        if let Some(old) = previous {
            self.entries.remove(&old);
        }
        Ok(id)
    }

    pub(crate) fn account(
        &mut self,
        id: &SessionId,
        now: Duration,
        activity: Activity,
    ) -> Result<AccountId, Refused> {
        let ordinal = self.ordinal(id)?;
        self.advance(now)?;
        let session = self.entries.get_mut(&ordinal).ok_or(Refused)?;
        if !session.live(now) {
            self.entries.remove(&ordinal);
            return Err(Refused);
        }
        match activity {
            Activity::Confirmed => session.last_action = now,
            Activity::Background => {}
        }
        Ok(session.account)
    }

    pub(crate) fn rotate(&mut self, id: &SessionId, now: Duration) -> Result<SessionId, Refused> {
        let ordinal = self.ordinal(id)?;
        self.advance(now)?;
        let session = self
            .entries
            .remove(&ordinal)
            .filter(|entry| entry.live(now))
            .ok_or(Refused)?;
        self.issue(session)
    }

    pub(crate) fn end(&mut self, id: &SessionId) {
        if let Ok(ordinal) = self.ordinal(id) {
            self.entries.remove(&ordinal);
        }
    }

    pub(crate) fn end_all(&mut self) {
        self.entries.clear();
        self.scope = SignInScope::default();
    }

    pub(crate) fn retain(&mut self, mut keep: impl FnMut(AccountId, ExistingMethod) -> bool) {
        self.entries
            .retain(|_, session| keep(session.account, session.method));
    }
}
