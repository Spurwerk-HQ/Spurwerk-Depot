// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Canvas dimensions and single-frame conversion for the synthetic video.

use spwk_depot_label_check::api::{FRAME_HEIGHT, FRAME_WIDTH};
use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, Document, HtmlCanvasElement, HtmlVideoElement};

use crate::Trial;

pub(super) fn read(document: &Document, video: &HtmlVideoElement) -> Trial<Vec<u8>> {
    let width = u32::try_from(FRAME_WIDTH).map_err(|error| JsValue::from(error.to_string()))?;
    let height = u32::try_from(FRAME_HEIGHT).map_err(|error| JsValue::from(error.to_string()))?;
    if video.video_width() != width || video.video_height() != height {
        return Err("unexpected frame size".into());
    }
    let canvas = document
        .create_element("canvas")?
        .dyn_into::<HtmlCanvasElement>()?;
    canvas.set_width(width);
    canvas.set_height(height);
    let context = canvas
        .get_context("2d")?
        .ok_or("canvas unavailable")?
        .dyn_into::<CanvasRenderingContext2d>()?;
    context.draw_image_with_html_video_element(video, 0.0, 0.0)?;
    let data = context
        .get_image_data(0.0, 0.0, width.into(), height.into())?
        .data();
    // The test stream contains only opaque greyscale pixels.
    Ok(data.0.into_iter().step_by(4).collect())
}
