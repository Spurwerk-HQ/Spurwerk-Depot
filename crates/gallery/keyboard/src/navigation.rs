// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Row motion and selection in the current sort order.

use core::cell::Cell;
use core::ops::RangeInclusive;

const SEARCH_DELAY_MS: f64 = 1_000.0;

#[derive(Default)]
pub(super) struct Table(Cell<Navigation>);

impl Table {
    pub(super) fn update<T>(&self, action: impl FnOnce(&mut Navigation) -> T) -> T {
        let mut state = self.0.take();
        let result = action(&mut state);
        self.0.set(state);
        result
    }

    pub(super) fn leave(&self) {
        self.0.set(Navigation::default());
    }
}

#[derive(Default)]
pub(super) struct Navigation {
    pub(super) cursor: Cursor,
    query: String,
    last_key: f64,
}

impl Navigation {
    pub(super) fn clear_query(&mut self) {
        self.query.clear();
    }

    pub(super) fn find<T>(
        &mut self,
        key: &str,
        time: f64,
        matches: impl Fn(&str) -> Option<T>,
    ) -> Option<T> {
        if time - self.last_key > SEARCH_DELAY_MS {
            self.clear_query();
        }
        self.last_key = time;
        let start = self.query.len();
        self.query.push_str(key);
        self.query.make_ascii_uppercase();
        let row = matches(&self.query).or_else(|| {
            if start == 0 {
                return None;
            }
            self.query.replace_range(..start, "");
            matches(&self.query)
        })?;
        self.cursor = Cursor::default();
        Some(row)
    }
}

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
