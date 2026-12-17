// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Evidence of the worker's effective permissions and visibility.

use crate::preview_refusal::{Control, PreviewRefusal};

/// Result of an independent isolation check for the current deployment.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Check {
    /// Evidence is unavailable or stale.
    #[default]
    Unverified,
    /// A required protection is absent.
    Missing,
    /// Every condition of the control has been demonstrated.
    Verified,
}

/// Verified worker restrictions required by OPS-03 and MED-03.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Isolation {
    /// Non-root, no privileged mode, all capabilities dropped and no privilege escalation.
    pub unprivileged: Check,
    /// The root filesystem is read-only.
    pub read_only_root: Check,
    /// Default process confinement is in effect.
    pub confinement: Check,
    /// No engine socket or device mounts are accessible.
    pub restricted_mounts: Check,
    /// Image layers contain no shell, package manager or secrets.
    pub minimal_image: Check,
    /// The worker has no network access.
    pub network_isolation: Check,
    /// No database, account data, signing keys, credentials or media library are accessible.
    pub data_isolation: Check,
    /// Only the current job's bounded local staging area is exposed.
    pub job_staging: Check,
}

impl Isolation {
    pub(crate) fn check(self) -> Result<(), PreviewRefusal> {
        let checks = [
            (Control::Unprivileged, self.unprivileged),
            (Control::ReadOnlyRoot, self.read_only_root),
            (Control::Confinement, self.confinement),
            (Control::RestrictedMounts, self.restricted_mounts),
            (Control::MinimalImage, self.minimal_image),
            (Control::NetworkIsolation, self.network_isolation),
            (Control::DataIsolation, self.data_isolation),
            (Control::JobStaging, self.job_staging),
        ];
        for (control, check) in checks {
            match check {
                Check::Unverified => return Err(PreviewRefusal::Unverified(control)),
                Check::Missing => return Err(PreviewRefusal::Missing(control)),
                Check::Verified => {}
            }
        }
        Ok(())
    }
}
