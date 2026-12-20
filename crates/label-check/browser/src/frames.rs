// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! One recurring video callback per active scan.

use std::rc::Rc;

use js_sys::{Function, Reflect};
use wasm_bindgen::prelude::{Closure, JsCast, JsValue};
use web_sys::HtmlVideoElement;

#[cfg(feature = "phone")]
use crate::decoder::Decoder;
use crate::{Status, Trial, TrialPage, pixels};

pub(super) struct Frames {
    request: Function,
    callback: JsValue,
    #[cfg(feature = "phone")]
    pub(super) decoder: Decoder,
}

impl Frames {
    fn schedule(&self, video: &HtmlVideoElement) -> Trial<()> {
        self.request.call1(video, &self.callback)?;
        Ok(())
    }
}

impl TrialPage {
    pub(super) fn watch(self: &Rc<Self>, video: &Rc<HtmlVideoElement>) -> Trial<()> {
        let request =
            Reflect::get(video, &"requestVideoFrameCallback".into())?.dyn_into::<Function>()?;
        let owner = Rc::downgrade(self);
        let pending = Rc::downgrade(video);
        let callback = Closure::<dyn FnMut(f64)>::new(move |now: f64| {
            let (Some(page), Some(element)) = (owner.upgrade(), pending.upgrade()) else {
                return;
            };
            if page.current.borrow().as_ref() != Some(&element) {
                return;
            }
            if page.update(&element, now).is_err() {
                page.cancel(Status::Manual);
            }
        })
        .into_js_value();
        let frames = Frames {
            request,
            callback,
            #[cfg(feature = "phone")]
            decoder: Decoder::start(self, video)?,
        };
        frames.schedule(video)?;
        *self.frames.borrow_mut() = Some(frames);
        Ok(())
    }

    #[cfg(feature = "phone")]
    fn update(&self, video: &HtmlVideoElement, now: f64) -> Trial<()> {
        if self.expired() || self.document.hidden() {
            return Err("expired or hidden".into());
        }
        Self::live_stream(video)?;
        let context = pixels::draw(&self.document, video)?;
        let active = self.frames.borrow();
        let frames = active.as_ref().ok_or("inactive preview")?;
        frames.decoder.sample(&context, now)?;
        frames.schedule(video)
    }

    #[cfg(not(feature = "phone"))]
    fn update(&self, video: &HtmlVideoElement, _now: f64) -> Trial<()> {
        use spwk_depot_label_check::api;

        let context = pixels::draw(&self.document, video)?;
        let pixels = pixels::greyscale(&pixels::snapshot(&context)?.data().0)?;
        let reading = api::read_frame(&pixels).map_err(|error| JsValue::from(error.to_string()))?;
        self.complete(video, reading)
    }
}
