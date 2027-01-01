// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Cumulative decode budgets for an isolated job.

use core::error::Error;
use core::fmt;
use core::time::Duration;

use crate::units::Bytes;

/// Count of animation frames.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub struct Frames(pub u64);

/// Count of image pages.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub struct Pages(pub u64);

/// The next complete decoded buffer, including row padding.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Surface {
    /// A frame of a still or animated image.
    Frame(Bytes),
    /// A page of a multi-page image.
    Page(Bytes),
}

/// Limits for one decoding pass, independent of the process memory cap.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DecodeLimits {
    /// Maximum frame count.
    pub frames: Frames,
    /// Maximum page count.
    pub pages: Pages,
    /// Total output across all surfaces, including discarded buffers.
    pub decoded: Bytes,
    /// Exclusive deadline measured from job start.
    pub timeout: Duration,
}

impl DecodeLimits {
    /// Opens a fresh budget for one admitted job.
    ///
    /// # Errors
    ///
    /// Rejects any zero ceiling.
    pub fn start(self) -> Result<DecodeJob, DecodeRefusal> {
        self.start_for(Selection::Batch)
    }

    fn start_for(self, selection: Selection) -> Result<DecodeJob, DecodeRefusal> {
        if self.frames.0 == 0 || self.pages.0 == 0 || self.decoded.0 == 0 || self.timeout.is_zero()
        {
            return Err(DecodeRefusal::InvalidLimits);
        }
        Ok(DecodeJob {
            limits: self,
            selection,
            usage: Usage::default(),
            elapsed: Duration::ZERO,
        })
    }
}

/// Resources charged during a completed pass.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Usage {
    /// Number of frames.
    pub frames: Frames,
    /// Number of pages.
    pub pages: Pages,
    /// Cumulative decoded bytes.
    pub decoded: Bytes,
}

#[derive(Debug)]
enum Selection {
    Batch,
    FirstSurface,
}

/// An active pass whose budget is consumed on refusal.
#[derive(Debug)]
pub struct DecodeJob {
    limits: DecodeLimits,
    selection: Selection,
    usage: Usage,
    elapsed: Duration,
}

impl DecodeJob {
    /// Opens a preview budget for the first frame or the first image page.
    /// The decoder supplies its byte ceiling before reserving any output.
    ///
    /// # Errors
    ///
    /// Rejects a zero byte ceiling.
    pub fn first_preview(decoded: Bytes) -> Result<Self, DecodeRefusal> {
        DecodeLimits {
            frames: Frames(1),
            pages: Pages(1),
            decoded,
            timeout: Duration::from_secs(120),
        }
        .start_for(Selection::FirstSurface)
    }

    /// Charges a complete surface before allocation using elapsed time since job start.
    ///
    /// # Errors
    ///
    /// Rejects an empty surface, expired or regressing time, or any exceeded ceiling.
    pub fn reserve(mut self, surface: Surface, elapsed: Duration) -> Result<Self, DecodeRefusal> {
        self.charge(surface, elapsed)?;
        Ok(self)
    }

    pub(crate) fn charge(
        &mut self,
        surface: Surface,
        elapsed: Duration,
    ) -> Result<(), DecodeRefusal> {
        self.check_time(elapsed)?;
        if matches!(self.selection, Selection::FirstSurface) && self.usage.decoded.0 != 0 {
            return Err(DecodeRefusal::AdditionalSurface);
        }
        let (count, bytes) = match surface {
            Surface::Frame(size) => {
                if self.usage.frames >= self.limits.frames {
                    return Err(DecodeRefusal::Frames);
                }
                (&mut self.usage.frames.0, size)
            }
            Surface::Page(size) => {
                if self.usage.pages >= self.limits.pages {
                    return Err(DecodeRefusal::Pages);
                }
                (&mut self.usage.pages.0, size)
            }
        };
        if bytes.0 == 0 {
            return Err(DecodeRefusal::Empty);
        }
        if bytes.0 > self.limits.decoded.0 - self.usage.decoded.0 {
            return Err(DecodeRefusal::DecodedBytes);
        }
        *count += 1;
        self.usage.decoded.0 += bytes.0;
        self.elapsed = elapsed;
        Ok(())
    }

    pub(crate) fn advance(&mut self, elapsed: Duration) -> Result<(), DecodeRefusal> {
        self.check_time(elapsed)?;
        self.elapsed = elapsed;
        Ok(())
    }

    /// Closes the budget after decoding and before publishing the preview.
    ///
    /// # Errors
    ///
    /// Rejects empty jobs and expired or regressing time.
    pub fn finish(self, elapsed: Duration) -> Result<Usage, DecodeRefusal> {
        self.check_time(elapsed)?;
        if self.usage.decoded.0 == 0 {
            return Err(DecodeRefusal::Empty);
        }
        Ok(self.usage)
    }

    fn check_time(&self, elapsed: Duration) -> Result<(), DecodeRefusal> {
        if elapsed < self.elapsed {
            return Err(DecodeRefusal::ClockReversed);
        }
        if elapsed >= self.limits.timeout {
            return Err(DecodeRefusal::Timeout);
        }
        Ok(())
    }
}

/// Reason for withholding a decoded preview.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum DecodeRefusal {
    /// At least one configured limit is zero.
    InvalidLimits,
    /// A surface or the entire pass is empty.
    Empty,
    /// A preview has already reserved its only frame or page.
    AdditionalSurface,
    /// Too many frames.
    Frames,
    /// Too many pages.
    Pages,
    /// Excess aggregate output.
    DecodedBytes,
    /// A timestamp precedes an earlier sample.
    ClockReversed,
    /// The job reached its deadline.
    Timeout,
}

impl fmt::Display for DecodeRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidLimits => "decoding limits must be positive",
            Self::Empty => "expected non-empty decoded output",
            Self::AdditionalSurface => "a preview accepts only the first frame or page",
            Self::Frames => "frame count exceeds the job limit",
            Self::Pages => "page count exceeds the job limit",
            Self::DecodedBytes => "total decoded bytes exceed the job limit",
            Self::ClockReversed => "elapsed decoding time decreased",
            Self::Timeout => "decoding deadline reached",
        })
    }
}

impl Error for DecodeRefusal {}
