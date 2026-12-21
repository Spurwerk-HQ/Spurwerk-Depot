// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Row motion and selection in the current sort order.

use core::ops::RangeInclusive;

pub(super) fn modifier(name: &str) -> bool {
    matches!(name, "Shift" | "Control" | "Meta")
}

#[derive(Clone, Copy)]
pub(super) enum Motion {
    Focus,
    Extend,
}

#[derive(Default)]
pub(super) struct Cursor {
    anchor: Option<usize>,
    last: Option<usize>,
}

impl Cursor {
    pub(super) fn travel(
        &mut self,
        current: usize,
        key: &str,
        count: usize,
        page: usize,
        motion: Motion,
    ) -> Option<usize> {
        let end = count.checked_sub(1)?;
        if current > end {
            return None;
        }
        let next = match key {
            "ArrowUp" | "ArrowLeft" => current.saturating_sub(1),
            "ArrowDown" | "ArrowRight" => current.saturating_add(1).min(end),
            "Home" => 0,
            "End" => end,
            "PageDown" => current.saturating_add(page.max(1)).min(end),
            "PageUp" => current.saturating_sub(page.max(1)),
            _ => return None,
        };
        match motion {
            Motion::Focus => self.anchor = Some(next),
            Motion::Extend if self.last != Some(current) => self.anchor = Some(current),
            Motion::Extend => {}
        }
        self.last = Some(next);
        Some(next)
    }

    pub(super) fn selection(&self, current: usize) -> RangeInclusive<usize> {
        let start = self.anchor.unwrap_or(current);
        start.min(current)..=start.max(current)
    }
}
