// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A viewfinder refresh never waits for a recognition slot.

use std::time::Duration;

const SAMPLE_INTERVAL: Duration = Duration::from_millis(200);

/// Work due for the current video frame.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FrameAction {
    /// Display the crop without reading its pixels back.
    Preview,
    /// Display the crop and send it to the idle reader.
    PreviewAndRead,
}

#[derive(Clone, Copy, Debug, Default)]
enum State {
    #[default]
    Starting,
    Idle(Duration),
    Reading(Duration),
}

/// Owns the sole recognition slot for one scan attempt.
#[derive(Debug, Default)]
pub struct ScanPacer(State);

impl ScanPacer {
    /// Accepts the initial ready signal once per attempt.
    #[must_use]
    pub fn ready(&mut self) -> bool {
        if let State::Starting = self.0 {
            self.0 = State::Idle(Duration::ZERO);
            return true;
        }
        false
    }

    /// Reserves a read only when the reader is idle and the frame timestamp is due.
    #[must_use]
    pub fn frame(&mut self, timestamp: Duration) -> FrameAction {
        if let State::Idle(earliest) = self.0
            && timestamp >= earliest
        {
            self.0 = State::Reading(timestamp.saturating_add(SAMPLE_INTERVAL));
            return FrameAction::PreviewAndRead;
        }
        FrameAction::Preview
    }

    /// Releases the slot only for a pending read, preserving its next start time.
    #[must_use]
    pub fn finish(&mut self) -> bool {
        if let State::Reading(earliest) = self.0 {
            self.0 = State::Idle(earliest);
            return true;
        }
        false
    }
}
