// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Local recognition of the visible crop in a dedicated module worker.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use js_sys::{Array, Reflect, Uint8ClampedArray};
use spwk_depot_label_check::api::{
    self, FRAME_HEIGHT, FRAME_WIDTH, FrameAction, IDENTIFIER, Reading, ScanPacer,
};
use wasm_bindgen::prelude::{Closure, JsCast, JsValue};
use web_sys::{
    CanvasRenderingContext2d, DedicatedWorkerGlobalScope, HtmlVideoElement, MessageEvent, Worker,
    WorkerOptions, WorkerType,
};

use crate::{Status, Trial, TrialPage, pixels};

const FRAME_BYTES: usize = FRAME_WIDTH * FRAME_HEIGHT * 4;

// Only a symbol kind crosses back. The trial recognises one fixed payload.
#[derive(Clone, Copy)]
enum Reply {
    Ready,
    Unreadable,
    Qr,
    Code128,
}

impl Reply {
    fn message(self) -> JsValue {
        match self {
            Self::Ready => "ready",
            Self::Unreadable => "unreadable",
            Self::Qr => "qr",
            Self::Code128 => "code128",
        }
        .into()
    }

    fn parse(value: &JsValue) -> Trial<Self> {
        [Self::Ready, Self::Unreadable, Self::Qr, Self::Code128]
            .into_iter()
            .find(|reply| reply.message() == *value)
            .ok_or_else(|| "invalid decoder response".into())
    }
}

pub(super) struct Decoder {
    worker: Worker,
    pacer: RefCell<ScanPacer>,
}

impl Drop for Decoder {
    fn drop(&mut self) {
        self.worker.set_onmessage(None);
        self.worker.set_onerror(None);
        self.worker.terminate();
    }
}

impl Decoder {
    pub(super) fn start(page: &Rc<TrialPage>, video: &Rc<HtmlVideoElement>) -> Trial<Self> {
        let options = WorkerOptions::new();
        options.set_type(WorkerType::Module);
        let interrupted = video.onerror().ok_or("missing interruption handler")?;
        let worker = Worker::new_with_options("./scan.js", &options)?;
        let owner = Rc::downgrade(page);
        let pending = Rc::downgrade(video);
        let received = Closure::<dyn FnMut(MessageEvent)>::new(move |event: MessageEvent| {
            let (Some(page), Some(element)) = (owner.upgrade(), pending.upgrade()) else {
                return;
            };
            if page.current.borrow().as_ref() != Some(&element) {
                return;
            }
            if page.receive(&element, &event.data()).is_err() {
                page.cancel(Status::Manual);
            }
        })
        .into_js_value();
        worker.set_onmessage(Some(received.unchecked_ref()));
        worker.set_onerror(Some(&interrupted));
        let decoder = Self {
            worker,
            pacer: RefCell::default(),
        };
        decoder
            .worker
            .add_event_listener_with_callback("messageerror", &interrupted)?;
        Ok(decoder)
    }

    pub(super) fn sample(&self, context: &CanvasRenderingContext2d, now: f64) -> Trial<()> {
        let timestamp = Duration::try_from_secs_f64(now / 1_000.0)
            .map_err(|error| JsValue::from(error.to_string()))?;
        if self.pacer.borrow_mut().frame(timestamp) == FrameAction::Preview {
            return Ok(());
        }
        let image = pixels::snapshot(context)?;
        let data = Reflect::get(&image, &"data".into())?.dyn_into::<Uint8ClampedArray>()?;
        let transfer = Array::of1(&data.buffer());
        self.worker.post_message_with_transfer(&data, &transfer)?;
        Ok(())
    }

    fn accept(&self, reply: Reply) -> Trial<Option<Reading<'static>>> {
        let mut pacer = self.pacer.borrow_mut();
        match reply {
            Reply::Ready if pacer.ready() => Ok(None),
            Reply::Unreadable if pacer.finish() => Ok(None),
            Reply::Qr if pacer.finish() => Ok(Some(Reading::Qr(IDENTIFIER.as_bytes()))),
            Reply::Code128 if pacer.finish() => Ok(Some(Reading::Code128(IDENTIFIER.as_bytes()))),
            Reply::Ready | Reply::Unreadable | Reply::Qr | Reply::Code128 => {
                Err("unexpected decoder state".into())
            }
        }
    }
}

impl TrialPage {
    fn receive(&self, video: &HtmlVideoElement, message: &JsValue) -> Trial<()> {
        if self.expired() || self.document.hidden() {
            return Err("expired or hidden".into());
        }
        let reply = Reply::parse(message)?;
        let reading = self
            .frames
            .borrow()
            .as_ref()
            .ok_or("inactive")?
            .decoder
            .accept(reply)?;
        if let Some(reading) = reading {
            self.complete(video, reading)?;
        }
        Ok(())
    }
}

fn recognise(data: JsValue) -> Trial<Reply> {
    let rgba = data.dyn_into::<Uint8ClampedArray>()?;
    let size = u32::try_from(FRAME_BYTES).map_err(|error| JsValue::from(error.to_string()))?;
    if rgba.length() != size || rgba.buffer().byte_length() != size {
        return Err("unexpected crop size".into());
    }
    let pixels = pixels::greyscale(&rgba.to_vec())?;
    match api::read_frame(&pixels) {
        Ok(Reading::Qr(_)) => Ok(Reply::Qr),
        Ok(Reading::Code128(_)) => Ok(Reply::Code128),
        Ok(Reading::Unreadable) => Ok(Reply::Unreadable),
        _ => Err("cannot read the trial frame".into()),
    }
}

pub(super) fn serve() -> Trial<()> {
    let scope = js_sys::global().dyn_into::<DedicatedWorkerGlobalScope>()?;
    let target = scope.clone();
    let handler =
        Closure::<dyn FnMut(MessageEvent) -> Trial<()>>::new(move |event: MessageEvent| {
            let reply = recognise(event.data())?;
            target.post_message(&reply.message())
        })
        .into_js_value();
    let failure =
        Closure::<dyn FnMut() -> Trial<()>>::new(|| Err("unreadable worker message".into()))
            .into_js_value();
    scope.add_event_listener_with_callback("messageerror", failure.unchecked_ref())?;
    scope.set_onmessage(Some(handler.unchecked_ref()));
    scope.post_message(&Reply::Ready.message())
}
