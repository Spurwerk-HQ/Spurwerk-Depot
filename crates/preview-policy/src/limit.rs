// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Requested ceilings and independently verified host enforcement.

use crate::preview_refusal::{Control, PreviewRefusal};

/// The host's effective hard limit for a resource.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Enforcement<T> {
    /// Enforcement has not been demonstrated for the current deployment.
    Unverified,
    /// The host does not enforce a finite ceiling.
    Missing,
    /// The host enforces this measured ceiling.
    Enforced(T),
}

/// A positive ceiling paired with independent observations from the current host.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Limit<T> {
    /// Largest resource allocation allowed by the deployment.
    pub configured: T,
    /// Current enforcement evidence, invalidated on deployment changes.
    pub observed: Enforcement<T>,
}

impl<T: Copy> Limit<T> {
    fn check(
        self,
        control: Control,
        valid: impl Fn(T) -> bool,
        within: impl FnOnce(T, T) -> bool,
    ) -> Result<(), PreviewRefusal> {
        if !valid(self.configured) {
            return Err(PreviewRefusal::Misconfigured(control));
        }
        let actual = match self.observed {
            Enforcement::Unverified => return Err(PreviewRefusal::Unverified(control)),
            Enforcement::Missing => return Err(PreviewRefusal::Missing(control)),
            Enforcement::Enforced(value) => value,
        };
        if !valid(actual) {
            return Err(PreviewRefusal::Misconfigured(control));
        }
        if !within(actual, self.configured) {
            return Err(PreviewRefusal::TooPermissive(control));
        }
        Ok(())
    }
}

impl<T: Copy + Ord> Limit<T> {
    pub(crate) fn check_maximum(self, control: Control, zero: T) -> Result<(), PreviewRefusal> {
        self.check(control, |v| v > zero, |actual, cap| actual <= cap)
    }
}

/// CPU time allocated to a worker within each scheduling period.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CpuQuota {
    /// Total CPU time in microseconds across all cores.
    pub budget_micros: u64,
    /// Scheduling period in microseconds.
    pub period_micros: u64,
}

impl Limit<CpuQuota> {
    pub(crate) fn check_cpu(self) -> Result<(), PreviewRefusal> {
        self.check(
            Control::Cpu,
            |quota| quota.budget_micros > 0 && quota.period_micros > 0,
            |actual, cap| {
                // Both cross-products fit exactly even for full-width counters.
                u128::from(actual.budget_micros) * u128::from(cap.period_micros)
                    <= u128::from(cap.budget_micros) * u128::from(actual.period_micros)
            },
        )
    }
}
