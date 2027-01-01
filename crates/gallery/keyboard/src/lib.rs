// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Isolated keyboard enhancement for synthetic gallery forms.

#![cfg(target_arch = "wasm32")]

#[path = "../../src/length_edit.rs"]
mod length_edit;
mod navigation;
mod rows;
mod spin;

use wasm_bindgen::prelude::{Closure, JsCast, JsValue, wasm_bindgen};
use web_sys::{Event, EventTarget, KeyboardEvent, PageTransitionEvent};

type Trial<T> = Result<T, JsValue>;

/// Adds local keyboard controls to the matching synthetic page.
///
/// # Errors
/// Returns the DOM error if the document or a required control is unavailable.
#[wasm_bindgen(start)]
pub fn start() -> Trial<()> {
    let document = web_sys::window()
        .and_then(|window| window.document())
        .ok_or("missing gallery document")?;
    if let Some(field) = document.get_element_by_id("length") {
        spin::attach(&document, field.dyn_into()?)?;
    }
    if let Some(table) = document.query_selector("table.results")? {
        rows::attach(&table)?;
    }
    let root = document
        .query_selector("body.flieder")?
        .ok_or("missing Flieder root")?;
    let window = document.default_view().ok_or("missing gallery window")?;
    let mut binding = Some(flieder_web::input::attach(&root)?);
    listen(&window, "pagehide", move |event| {
        if !event
            .dyn_ref::<PageTransitionEvent>()
            .is_some_and(PageTransitionEvent::persisted)
        {
            drop(binding.take());
        }
        Ok(())
    })
}

fn listen(
    target: &EventTarget,
    name: &str,
    mut handler: impl FnMut(Event) -> Trial<()> + 'static,
) -> Trial<()> {
    let listener = Closure::<dyn FnMut(Event)>::new(move |event| {
        if let Err(error) = handler(event) {
            wasm_bindgen::throw_val(error);
        }
    });
    target.add_event_listener_with_callback(name, listener.into_js_value().unchecked_ref())
}

fn key(event: Event) -> Option<KeyboardEvent> {
    let key = event.dyn_into::<KeyboardEvent>().ok()?;
    (!key.default_prevented() && !key.is_composing() && !key.alt_key()).then_some(key)
}
