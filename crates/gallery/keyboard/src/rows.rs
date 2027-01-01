// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Optional movement on vehicle links in the native results table.

use std::rc::Rc;

use wasm_bindgen::JsCast;
use web_sys::{Element, FocusEvent, HtmlElement, HtmlInputElement, KeyboardEvent, Node};

use crate::Trial;
use crate::navigation::{Motion, Navigation, Table};

struct Row {
    item: HtmlElement,
    link: HtmlElement,
    checkbox: HtmlInputElement,
    number: String,
}

struct Results {
    rows: Vec<Row>,
}

fn read_results(table: &Element) -> Trial<Results> {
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
    Ok(Results { rows })
}

pub(super) fn attach(table: &Element) -> Trial<()> {
    let results = read_results(table)?;
    let navigation = Rc::new(Table::default());
    let on_exit = Rc::clone(&navigation);
    crate::listen(table, "focusout", move |event| {
        let table = event
            .current_target()
            .and_then(|target| target.dyn_into::<Node>().ok());
        let next = event
            .dyn_ref::<FocusEvent>()
            .and_then(FocusEvent::related_target)
            .and_then(|target| target.dyn_into::<Node>().ok());
        if !table.is_some_and(|node| node.contains(next.as_ref())) {
            on_exit.leave();
        }
        Ok(())
    })?;
    crate::listen(table, "keydown", move |event| {
        if let Some(key) = crate::key(event) {
            // Finish updating before focus dispatches a synchronous focusout.
            if let Some(link) = navigation.update(|state| results.handle(&key, state))? {
                link.focus()?;
            }
        }
        Ok(())
    })
}

impl Results {
    fn handle(&self, key: &KeyboardEvent, state: &mut Navigation) -> Trial<Option<&HtmlElement>> {
        let Some(target) = key.target() else {
            return Ok(None);
        };
        let Some(current) = self
            .rows
            .iter()
            .position(|row| row.link.unchecked_ref::<web_sys::EventTarget>() == &target)
        else {
            *state = Navigation::default();
            return Ok(None);
        };
        let name = key.key();
        if crate::navigation::modifier(&name) {
            return Ok(None);
        }
        let toggle = key.ctrl_key() || key.meta_key();
        if name == " " {
            key.prevent_default();
            if !key.repeat() {
                self.select(current, key, state);
            }
            return Ok(None);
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
        if let Some(next) = state
            .cursor
            .travel(current, &name, self.rows.len(), page, motion)
        {
            state.clear_query();
            key.prevent_default();
            if key.shift_key() {
                self.extend(next, state);
            }
            return Ok(Some(&self.rows.get(next).ok_or("missing result")?.link));
        }
        if !toggle && is_number_key(&name) {
            return Ok(state.find(&name, key.time_stamp(), |query| {
                self.rows
                    .iter()
                    .find(|row| row.number.starts_with(query) || row.number.ends_with(query))
                    .map(|row| &row.link)
            }));
        }
        *state = Navigation::default();
        Ok(None)
    }

    fn select(&self, current: usize, key: &KeyboardEvent, state: &mut Navigation) {
        if key.shift_key() {
            self.extend(current, state);
        } else {
            *state = Navigation::default();
            if key.ctrl_key() || key.meta_key() {
                if let Some(row) = self.rows.get(current) {
                    row.checkbox.set_checked(!row.checkbox.checked());
                }
            } else {
                self.extend(current, state);
            }
        }
    }

    fn extend(&self, current: usize, state: &Navigation) {
        let selected = state.cursor.selection(current);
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
}

fn is_number_key(name: &str) -> bool {
    matches!(
        name.as_bytes(),
        [b'0'..=b'9' | b'a'..=b'z' | b'A'..=b'Z' | b'-']
    )
}
