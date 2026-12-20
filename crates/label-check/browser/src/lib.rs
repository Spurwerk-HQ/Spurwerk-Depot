// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Isolated single-label trial with a synthetic provider by default.

#![cfg(target_arch = "wasm32")]

mod pixels;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use js_sys::Reflect;
use spwk_depot_label_check::api::{Capture, Decision, Visibility};
use wasm_bindgen::prelude::*;
use web_sys::{
    Document, HtmlElement, HtmlVideoElement, MediaDevices, MediaStream, MediaStreamConstraints,
    MediaStreamTrack,
};

#[cfg(not(feature = "phone"))]
const TRIAL_TIMEOUT_MS: i32 = 2_000;
#[cfg(feature = "phone")]
const TRIAL_TIMEOUT_MS: i32 = 20_000;
#[cfg(feature = "phone")]
const SAMPLE_INTERVAL_MS: f64 = 200.0;

type Trial<T> = Result<T, JsValue>;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Scanning,
    Manual,
    Cancelled,
    Refused,
    Review,
}

enum FrameStep {
    Retry,
    Done,
}

struct TrialPage {
    window: web_sys::Window,
    timeout: Cell<Option<i32>>,
    document: Document,
    control: HtmlElement,
    status: HtmlElement,
    review: HtmlElement,
    source: MediaDevices,
    current: RefCell<Option<HtmlVideoElement>>,
    #[cfg(feature = "phone")]
    deadline: Cell<f64>,
}

fn stop(stream: &MediaStream) {
    for value in stream.get_tracks() {
        let track = value.unchecked_into::<MediaStreamTrack>();
        track.set_onended(None);
        track.set_onmute(None);
        track.stop();
    }
}

impl TrialPage {
    fn show(&self, state: Status) {
        let message = match state {
            Status::Scanning => "data-active",
            Status::Manual => "data-manual",
            Status::Cancelled => "data-cancelled",
            Status::Refused => "data-refused",
            Status::Review => "data-found",
        };
        let label = if state == Status::Scanning {
            "data-stop"
        } else {
            "data-start"
        };
        self.control
            .set_text_content(self.control.get_attribute(label).as_deref());
        self.status
            .set_text_content(self.control.get_attribute(message).as_deref());
        self.review.set_text_content(None);
        self.review.set_hidden(true);
    }

    fn cancel(&self, reason: Status) {
        if let Some(video) = self.current.take() {
            if let Some(id) = self.timeout.take() {
                self.window.clear_timeout_with_handle(id);
            }
            video.set_onerror(None);
            if let Some(stream) = video.src_object() {
                stop(&stream);
                video.set_src_object(None);
            }
            #[cfg(feature = "phone")]
            if let Some(view) = self.document.get_element_by_id("viewfinder") {
                view.set_text_content(None);
            }
            self.show(reason);
        }
    }

    fn read(&self, video: &HtmlVideoElement) -> Trial<FrameStep> {
        use spwk_depot_label_check::api::{Reading, read_frame};

        let stream = video.src_object().ok_or("no stream")?;
        let track = stream
            .get_video_tracks()
            .get(0)
            .dyn_into::<MediaStreamTrack>()?;
        if !stream.active() || track.muted() {
            return Err("interrupted".into());
        }
        let data = pixels::read(&self.document, video)?;
        let reading = read_frame(&data).map_err(|error| JsValue::from(error.to_string()))?;
        #[cfg(feature = "phone")]
        if self.expired() {
            return Err("expired".into());
        }
        if matches!(reading, Reading::Unreadable) {
            return Ok(FrameStep::Retry);
        }
        let capture = Capture::started(|| self.cancel(Status::Manual));
        let result = capture.complete(reading, || {
            if stream.active() || self.control.has_attribute("data-denied") {
                Visibility::Denied
            } else {
                Visibility::Permitted
            }
        });
        if let Decision::Review(number) = result {
            self.show(Status::Review);
            self.review.set_text_content(Some(number));
            self.review.set_hidden(false);
        }
        Ok(FrameStep::Done)
    }

    fn next_frame(self: &Rc<Self>, video: &HtmlVideoElement, earliest: f64) -> Trial<()> {
        let page = Rc::downgrade(self);
        let pending = js_sys::WeakRef::new(video);
        let ready = Closure::<dyn FnMut(f64)>::new(move |now: f64| {
            let (Some(page), Some(element)) = (page.upgrade(), pending.deref()) else {
                return;
            };
            if page.current.borrow().as_ref() != Some(&element) {
                return;
            }
            if page.sample(&element, now, earliest).is_err() {
                page.cancel(Status::Manual);
            }
        })
        .into_js_value();
        let method = Reflect::get(video, &"requestVideoFrameCallback".into())?
            .dyn_into::<js_sys::Function>()?;
        method.call1(video, &ready)?;
        Ok(())
    }

    fn sample(self: &Rc<Self>, video: &HtmlVideoElement, now: f64, earliest: f64) -> Trial<()> {
        #[cfg(feature = "phone")]
        if self.expired() {
            return Err("expired".into());
        }
        if now < earliest {
            return self.next_frame(video, earliest);
        }
        if let FrameStep::Retry = self.read(video)? {
            #[cfg(feature = "phone")]
            return self.next_frame(video, now + SAMPLE_INTERVAL_MS);
            #[cfg(not(feature = "phone"))]
            self.cancel(Status::Manual);
        }
        Ok(())
    }

    #[cfg(feature = "phone")]
    fn expired(&self) -> bool {
        self.window
            .performance()
            .is_none_or(|clock| clock.now() >= self.deadline.get())
    }

    fn attach(self: &Rc<Self>, video: &HtmlVideoElement, stream: &MediaStream) {
        if self.current.borrow().as_ref() != Some(video) {
            stop(stream);
            return;
        }
        #[cfg(feature = "phone")]
        if self.expired() {
            stop(stream);
            self.cancel(Status::Manual);
            return;
        }
        let tracks = stream.get_video_tracks();
        if !stream.active() || tracks.length() != 1 || stream.get_tracks().length() != 1 {
            stop(stream);
            self.cancel(Status::Manual);
            return;
        }
        let track = tracks.get(0).unchecked_into::<MediaStreamTrack>();
        let bind = |callback: fn(&Self, &HtmlVideoElement)| {
            let page = Rc::downgrade(self);
            let weak_video = js_sys::WeakRef::new(video);
            Closure::<dyn FnMut()>::new(move || {
                if let (Some(page), Some(element)) = (page.upgrade(), weak_video.deref())
                    && page.current.borrow().as_ref() == Some(&element)
                {
                    callback(&page, &element);
                }
            })
            .into_js_value()
        };
        let interrupted = bind(|page, _| page.cancel(Status::Manual));
        video.set_onerror(Some(interrupted.unchecked_ref()));
        track.set_onended(Some(interrupted.unchecked_ref()));
        track.set_onmute(Some(interrupted.unchecked_ref()));
        video.set_src_object(Some(stream));
        let Ok(started) = video.play() else {
            self.cancel(Status::Manual);
            return;
        };
        let page = Rc::clone(self);
        let pending = video.clone();
        let failure = Closure::<dyn FnMut(JsValue)>::new(move |_| {
            if page.current.borrow().as_ref() == Some(&pending) {
                page.cancel(Status::Manual);
            }
        });
        let _handled = started.catch(&failure);
        drop(failure.into_js_value());
        if self.next_frame(video, 0.0).is_err() {
            self.cancel(Status::Manual);
        }
    }

    fn arm_timeout(self: &Rc<Self>, video: &HtmlVideoElement) -> Trial<()> {
        let page = Rc::downgrade(self);
        let pending = video.clone();
        let expire = Closure::<dyn FnMut()>::new(move || {
            if let Some(page) = page.upgrade()
                && page.current.borrow().as_ref() == Some(&pending)
            {
                page.cancel(Status::Manual);
            }
        })
        .into_js_value();
        let id = self
            .window
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                expire.unchecked_ref(),
                TRIAL_TIMEOUT_MS,
            )?;
        self.timeout.set(Some(id));
        Ok(())
    }

    fn toggle(self: &Rc<Self>) -> Trial<()> {
        if self.current.borrow().is_some() {
            self.cancel(Status::Cancelled);
            return Ok(());
        }
        let video = self
            .document
            .create_element("video")?
            .dyn_into::<HtmlVideoElement>()?;
        video.set_muted(true);
        *self.current.borrow_mut() = Some(video.clone());
        self.show(Status::Scanning);
        #[cfg(feature = "phone")]
        {
            self.deadline
                .set(self.window.performance().ok_or("clock")?.now() + f64::from(TRIAL_TIMEOUT_MS));
            video.set_attribute("playsinline", "")?;
        }
        self.arm_timeout(&video)?;
        let constraints = MediaStreamConstraints::new();
        constraints.set_audio_bool(false);
        #[cfg(not(feature = "phone"))]
        constraints.set_video_bool(true);
        #[cfg(feature = "phone")]
        {
            let camera = web_sys::MediaTrackConstraints::new();
            camera.set_facing_mode_str("environment");
            constraints.set_video_media_track_constraints(&camera);
        }
        let promise = self.source.get_user_media_with_constraints(&constraints)?;
        let page = Rc::clone(self);
        let requested = video.clone();
        let accept = Closure::<dyn FnMut(JsValue)>::new(move |value: JsValue| {
            if let Some(stream) = value.dyn_ref::<MediaStream>() {
                page.attach(&requested, stream);
            } else if page.current.borrow().as_ref() == Some(&requested) {
                page.cancel(Status::Manual);
            }
        });
        let page = Rc::clone(self);
        let reject = Closure::<dyn FnMut(JsValue)>::new(move |reason: JsValue| {
            if page.current.borrow().as_ref() == Some(&video) {
                let status = match Reflect::get(&reason, &"name".into()) {
                    Ok(name) if name == "NotAllowedError" => Status::Refused,
                    _ => Status::Manual,
                };
                page.cancel(status);
            }
        });
        let _settled = promise.then2(&accept, &reject);
        drop((accept.into_js_value(), reject.into_js_value()));
        Ok(())
    }
}

#[cfg(not(feature = "phone"))]
fn provider(window: &web_sys::Window) -> Trial<MediaDevices> {
    let fixture = Reflect::get(window, &"depotFixture".into())?;
    if !fixture.is_object() || fixture.is_instance_of::<MediaDevices>() {
        return Err("expected synthetic stream provider".into());
    }
    Ok(fixture.unchecked_into())
}

#[cfg(feature = "phone")]
fn provider(window: &web_sys::Window) -> Trial<MediaDevices> {
    if !window.is_secure_context() || window.top()?.as_ref() != Some(window) {
        return Err("expected a secure top-level page".into());
    }
    window.navigator().media_devices()
}

/// Enables the controls for the selected trial without starting capture.
///
/// # Errors
/// Returns an error if the fixed trial environment is missing.
#[wasm_bindgen(start)]
pub fn start() -> Trial<()> {
    let window = web_sys::window().ok_or("window")?;
    let source = provider(&window)?;
    let document = window.document().ok_or("document")?;
    let element = |id| {
        document
            .get_element_by_id(id)
            .ok_or(JsValue::from("control"))?
            .dyn_into::<HtmlElement>()
            .map_err(JsValue::from)
    };
    let page = Rc::new(TrialPage {
        window: window.clone(),
        timeout: Cell::new(None),
        control: element("scan")?,
        status: element("scan-status")?,
        review: element("scan-box")?,
        document: document.clone(),
        source,
        #[cfg(feature = "phone")]
        deadline: Cell::new(0.0),
        current: RefCell::new(None),
    });
    let trial = Rc::clone(&page);
    let toggle = Closure::<dyn FnMut()>::new(move || {
        if trial.toggle().is_err() {
            trial.cancel(Status::Manual);
        }
    })
    .into_js_value();
    let trial = Rc::clone(&page);
    let cancel =
        Closure::<dyn FnMut()>::new(move || trial.cancel(Status::Cancelled)).into_js_value();
    window.add_event_listener_with_callback("pagehide", cancel.unchecked_ref())?;
    document.add_event_listener_with_callback("visibilitychange", cancel.unchecked_ref())?;
    page.control.set_onclick(Some(toggle.unchecked_ref()));
    element("scan-panel")?.set_hidden(false);
    Ok(())
}
