// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Local scan and keyboard paths for the fixed test box.

use std::fmt;

/// Short number of the only box in the public trial.
pub const NUMBER: &str = "H0-017";
/// Exact payload of both trial symbols.
pub const IDENTIFIER: &str = "04270361589204617385";

/// Output of the local test reader for one attempt.
#[non_exhaustive]
#[derive(Clone, Copy)]
pub enum Reading<'a> {
    /// A single QR payload.
    Qr(&'a [u8]),
    /// A single Code 128 payload.
    Code128(&'a [u8]),
    /// No unique supported symbol.
    Unreadable,
}

impl fmt::Debug for Reading<'_> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::Qr(_) => "Qr(..)",
            Self::Code128(_) => "Code128(..)",
            Self::Unreadable => "Unreadable",
        })
    }
}

/// Current permission to display the synthetic box.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Visibility {
    /// The box is visible to the current user.
    Permitted,
    /// The box is hidden or the grant is no longer valid.
    Denied,
}

/// Result for the existing form, with no stock operation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Decision {
    /// Show the matched box number for review.
    Review(&'static str),
    /// Do not disclose whether the box exists.
    Unavailable,
    /// Offer the manual field after an unsuccessful scan.
    ManualEntry,
}

/// Guard for one trial capture, released on cancellation or completion.
#[must_use]
pub struct Capture<F: FnOnce()> {
    stop: Option<F>,
}

impl<F: FnOnce()> fmt::Debug for Capture<F> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("Capture").finish_non_exhaustive()
    }
}

impl<F: FnOnce()> Capture<F> {
    /// Takes responsibility for stopping a capture already started by explicit action.
    pub fn started(stop: F) -> Self {
        Self { stop: Some(stop) }
    }

    /// Releases the capture before checking current access to a recognised box.
    pub fn complete(self, reading: Reading<'_>, check: impl FnOnce() -> Visibility) -> Decision {
        drop(self);
        match reading {
            Reading::Qr(payload) | Reading::Code128(payload) => resolve(payload, check),
            Reading::Unreadable => Decision::ManualEntry,
        }
    }
}

impl<F: FnOnce()> Drop for Capture<F> {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            stop();
        }
    }
}

/// Checks the printed number or exact keyboard scanner payload in the local trial.
pub fn submit(input: &[u8], check: impl FnOnce() -> Visibility) -> Decision {
    let payload = if input == NUMBER.as_bytes() {
        IDENTIFIER.as_bytes()
    } else {
        input
    };
    resolve(payload, check)
}

fn resolve(payload: &[u8], check: impl FnOnce() -> Visibility) -> Decision {
    if payload != IDENTIFIER.as_bytes() {
        return Decision::Unavailable;
    }
    match check() {
        Visibility::Permitted => Decision::Review(NUMBER),
        Visibility::Denied => Decision::Unavailable,
    }
}
