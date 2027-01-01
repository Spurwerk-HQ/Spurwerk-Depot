// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Whole-second delays for synthetic admission and proof refusals.

use core::num::NonZeroU64;
use core::time::Duration;

/// Rounds up a service delay to at least one whole second.
pub(crate) fn seconds(remaining: Duration) -> NonZeroU64 {
    let round_up = u64::from(remaining.subsec_nanos() != 0);
    NonZeroU64::new(remaining.as_secs().saturating_add(round_up)).unwrap_or(NonZeroU64::MIN)
}
