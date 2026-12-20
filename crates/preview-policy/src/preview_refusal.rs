// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reasons to defer or disable preview processing.

use core::error::Error;
use core::fmt;

/// The required protection that prevented a preview.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Control {
    /// CPU bandwidth.
    Cpu,
    /// Worker memory.
    Memory,
    /// Process count.
    Processes,
    /// Temporary storage.
    Scratch,
    /// Privileges and capabilities.
    Unprivileged,
    /// Root filesystem permissions.
    ReadOnlyRoot,
    /// Process confinement.
    Confinement,
    /// Host socket and device access.
    RestrictedMounts,
    /// Image layer contents.
    MinimalImage,
    /// Network access.
    NetworkIsolation,
    /// Access to data and credentials.
    DataIsolation,
    /// Visibility of other jobs.
    JobStaging,
    /// Evidence from the expected worker and deployment.
    ObservationSource,
    /// A newer observation for each check of the worker.
    ObservationOrder,
    /// Exclusive job execution.
    SingleJob,
}

/// Why the scheduler must withhold a preview job.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum PreviewRefusal {
    /// Operator action is required to establish effective protection.
    Unverified(Control),
    /// A required protection is absent.
    Missing(Control),
    /// A configured or observed limit is invalid.
    Misconfigured(Control),
    /// Host enforcement permits more than the configured maximum.
    TooPermissive(Control),
    /// The scheduler may retry when the current job finishes.
    Busy,
}

impl PreviewRefusal {
    /// Identifies the control to report to the operator, if any.
    #[must_use]
    pub fn operator_alert(self) -> Option<Control> {
        match self {
            Self::Unverified(control)
            | Self::Missing(control)
            | Self::Misconfigured(control)
            | Self::TooPermissive(control) => Some(control),
            Self::Busy => None,
        }
    }
}

impl fmt::Display for PreviewRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unverified(control) => write!(f, "unverified preview control {control:?}"),
            Self::Missing(control) => write!(f, "missing preview control {control:?}"),
            Self::Misconfigured(control) => write!(f, "invalid preview limit {control:?}"),
            Self::TooPermissive(control) => {
                write!(f, "worker exceeds configured {control:?} limit")
            }
            Self::Busy => f.write_str("preview worker already occupied"),
        }
    }
}

impl Error for PreviewRefusal {}
