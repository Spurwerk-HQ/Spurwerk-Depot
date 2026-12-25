// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Optional movement on vehicle links in the native results table.

use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement, HtmlInputElement, KeyboardEvent};

use crate::Trial;
use crate::navigation::{Cursor, Motion};

const SEARCH_DELAY_MS: f64 = 1_000.0;

struct Row {
    item: HtmlElement,
    link: HtmlElement,
    checkbox: HtmlInputElement,
    number: String,
}

struct Results {
    rows: Vec<Row>,
    cursor: Cursor,
    query: String,
    last_key: f64,
}

pub(super) fn attach(table: &Element) -> Trial<()> {
    let items = table.query_selector_all("tbody tr")?;
    let mut rows = Vec::new();
    for index in 0..items.length() {
        let item = items
            .item(index)
            .ok_or("missing vehicle")?
            .dyn_into::<HtmlElement>()?;
        let link = item
            .query_selector("a.number")?
            .ok_or("missing vehicle link")?
            .dyn_into::<HtmlElement>()?;
        let checkbox = item
            .query_selector("input[type=checkbox]")?
            .ok_or("missing vehicle checkbox")?
            .dyn_into()?;
        let number = link.inner_text().to_ascii_uppercase();
        rows.push(Row {
            item,
            link,
            checkbox,
            number,
        });
    }
    let mut results = Results {
        rows,
        cursor: Cursor::default(),
        query: String::new(),
        last_key: 0.0,
    };
    crate::listen(table, "keydown", move |event| {
        if let Some(key) = crate::key(event) {
            results.handle(&key)?;
        }
        Ok(())
    })
}

impl Results {
    fn handle(&mut self, key: &KeyboardEvent) -> Trial<()> {
        let Some(target) = key.target() else {
            return Ok(());
        };
        let Some(current) = self
            .rows
            .iter()
            .position(|row| row.link.unchecked_ref::<web_sys::EventTarget>() == &target)
        else {
            self.reset();
            return Ok(());
        };
        let name = key.key();
        if crate::navigation::modifier(&name) {
            return Ok(());
        }
        let toggle = key.ctrl_key() || key.meta_key();
        if name == " " {
            key.prevent_default();
            if !key.repeat() {
                self.select(current, key);
            }
            return Ok(());
        }
        let motion = if key.shift_key() {
            Motion::Extend
        } else {
            Motion::Focus
        };
        let page = if matches!(name.as_str(), "PageUp" | "PageDown") {
            self.page_size(current)?
        } else {
            1
        };
        if let Some(next) = self
            .cursor
            .travel(current, &name, self.rows.len(), page, motion)
        {
            self.query.clear();
            key.prevent_default();
            if key.shift_key() {
                self.extend(next);
            }
            self.rows.get(next).ok_or("missing result")?.link.focus()?;
        } else if !toggle && is_number_key(&name) {
            self.find(&name, key.time_stamp())?;
        } else {
            self.reset();
        }
        Ok(())
    }

    fn reset(&mut self) {
        self.query.clear();
        self.cursor = Cursor::default();
    }

    fn select(&mut self, current: usize, key: &KeyboardEvent) {
        if key.shift_key() {
            self.extend(current);
        } else {
            self.reset();
            if key.ctrl_key() || key.meta_key() {
                if let Some(row) = self.rows.get(current) {
                    row.checkbox.set_checked(!row.checkbox.checked());
                }
            } else {
                self.extend(current);
            }
        }
    }

    fn extend(&self, current: usize) {
        let selected = self.cursor.selection(current);
        for (index, row) in self.rows.iter().enumerate() {
            row.checkbox.set_checked(selected.contains(&index));
        }
    }

    fn page_size(&self, current: usize) -> Trial<usize> {
        let item = &self
            .rows
            .get(current)
            .ok_or("missing current vehicle")?
            .item;
        let root = item
            .owner_document()
            .and_then(|document| document.document_element())
            .ok_or("missing document")?;
        usize::try_from(root.client_height() / item.offset_height().max(1))
            .map_err(|_negative| "invalid page size".into())
    }

    fn find(&mut self, key: &str, time: f64) -> Trial<()> {
        if time - self.last_key > SEARCH_DELAY_MS {
            self.query.clear();
        }
        self.last_key = time;
        self.query.push_str(key);
        self.query.make_ascii_uppercase();
        let matches = |query: &str| {
            self.rows
                .iter()
                .find(|row| row.number.starts_with(query) || row.number.ends_with(query))
        };
        let vehicle = matches(&self.query).or_else(|| {
            self.query.clear();
            self.query.push_str(key);
            self.query.make_ascii_uppercase();
            matches(&self.query)
        });
        if let Some(row) = vehicle {
            self.cursor = Cursor::default();
            row.link.focus()?;
        }
        Ok(())
    }
}

fn is_number_key(name: &str) -> bool {
    matches!(
        name.as_bytes(),
        [b'0'..=b'9' | b'a'..=b'z' | b'A'..=b'Z' | b'-']
    )
}
