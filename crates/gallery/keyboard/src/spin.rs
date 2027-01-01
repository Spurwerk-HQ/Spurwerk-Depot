// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Coupling length keys for the bilingual I0 form.

use std::rc::Rc;

use js_sys::{JsString, Reflect};

use spwk_depot_equipment::api::{DecimalMark, EntryError, Length};
use wasm_bindgen::JsCast;
use web_sys::{Document, HtmlElement, HtmlInputElement};

use crate::Trial;
use crate::length_edit::{self, Action, Correction};

struct Editor {
    field: HtmlInputElement,
    mark: DecimalMark,
    correction: HtmlElement,
    previous: Option<HtmlElement>,
}

pub(super) fn attach(document: &Document, field: HtmlInputElement) -> Trial<()> {
    let language = document
        .document_element()
        .and_then(|html| html.get_attribute("lang"));
    let mark = match language.as_deref() {
        Some("de-DE") => DecimalMark::Comma,
        Some("en-GB") => DecimalMark::Point,
        _ => return Err("unsupported gallery language".into()),
    };
    let editor = Rc::new(Editor {
        field,
        mark,
        correction: document
            .get_element_by_id("step-error")
            .ok_or("missing correction")?
            .dyn_into()?,
        previous: document
            .query_selector(".feedback:not(#step-error)")?
            .map(JsCast::dyn_into)
            .transpose()?,
    });
    let typing = Rc::clone(&editor);
    crate::listen(&editor.field, "input", move |_| {
        typing.clear()?;
        typing.reflect()
    })?;
    let stepping = Rc::clone(&editor);
    crate::listen(&editor.field, "keydown", move |event| {
        let Some(key) = crate::key(event) else {
            return Ok(());
        };
        if key.ctrl_key() || key.meta_key() || key.shift_key() {
            return Ok(());
        }
        let action = match key.key().as_str() {
            "ArrowUp" => Action::More,
            "ArrowDown" => Action::Less,
            "PageUp" => Action::PageUp,
            "PageDown" => Action::PageDown,
            _ => return Ok(()),
        };
        key.prevent_default();
        stepping.step(action)
    })?;
    editor.reflect()
}

impl Editor {
    fn evaluate(&self, action: Action) -> Trial<Result<Length, EntryError>> {
        let text = Reflect::get(&self.field, &"value".into())?.dyn_into::<JsString>()?;
        // UTF-16 length is a lower bound for the UTF-8 byte count.
        if text.length() as usize > Length::ENTRY_BYTES {
            return Ok(Err(EntryError::TooLong));
        }
        Ok(action.apply(self.mark, &String::from(text)))
    }

    fn clear(&self) -> Trial<()> {
        if let Some(previous) = &self.previous {
            previous.set_hidden(true);
        }
        self.correction.set_hidden(true);
        self.field.remove_attribute("aria-invalid")?;
        self.field.set_attribute("aria-describedby", "hint")
    }

    fn step(&self, action: Action) -> Trial<()> {
        self.clear()?;
        match self.evaluate(action)? {
            Ok(value) => self
                .field
                .set_value(&length_edit::millimetres(self.mark, value)),
            Err(error) => {
                let message = self
                    .correction
                    .get_attribute(Correction::for_error(error).attribute())
                    .ok_or("missing length message")?;
                self.correction.set_text_content(Some(&message));
                self.correction.set_hidden(false);
                self.field.set_attribute("aria-invalid", "true")?;
                self.field
                    .set_attribute("aria-describedby", "hint step-error")?;
            }
        }
        self.reflect()
    }

    fn reflect(&self) -> Trial<()> {
        let Ok(value) = self.evaluate(Action::Check)? else {
            for name in [
                "role",
                "aria-valuemin",
                "aria-valuemax",
                "aria-valuenow",
                "aria-valuetext",
            ] {
                self.field.remove_attribute(name)?;
            }
            return Ok(());
        };
        let maximum = Length::from_micrometres(Length::MAX_MICROMETRES).ok_or("invalid maximum")?;
        self.field.set_attribute("aria-valuemin", "0.001")?;
        self.field.set_attribute(
            "aria-valuemax",
            &length_edit::millimetres(DecimalMark::Point, maximum),
        )?;
        self.field.set_attribute(
            "aria-valuenow",
            &length_edit::millimetres(DecimalMark::Point, value),
        )?;
        let local = length_edit::millimetres(self.mark, value);
        self.field
            .set_attribute("aria-valuetext", &format!("{local} mm"))?;
        self.field.set_attribute("role", "spinbutton")
    }
}
