// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Canvas dimensions and single-frame conversion for the single-label scanner.

use spwk_depot_label_check::api::{FRAME_HEIGHT, FRAME_WIDTH};
use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, Document, HtmlCanvasElement, HtmlVideoElement};

use crate::Trial;

pub(super) fn read(document: &Document, video: &HtmlVideoElement) -> Trial<Vec<u8>> {
    let width = u32::try_from(FRAME_WIDTH).map_err(|error| JsValue::from(error.to_string()))?;
    let height = u32::try_from(FRAME_HEIGHT).map_err(|error| JsValue::from(error.to_string()))?;
    #[cfg(not(feature = "phone"))]
    if video.video_width() != width || video.video_height() != height {
        return Err("unexpected frame size".into());
    }
    let canvas = canvas(document, width, height)?;
    let context = canvas
        .get_context("2d")?
        .ok_or("canvas unavailable")?
        .dyn_into::<CanvasRenderingContext2d>()?;
    #[cfg(not(feature = "phone"))]
    context.draw_image_with_html_video_element(video, 0.0, 0.0)?;
    #[cfg(feature = "phone")]
    draw_strip(&context, video, width.into(), height.into())?;
    let data = context
        .get_image_data(0.0, 0.0, width.into(), height.into())?
        .data();
    Ok(data
        .0
        .as_chunks::<4>()
        .0
        .iter()
        .copied()
        .map(grey)
        .collect())
}

fn canvas(document: &Document, width: u32, height: u32) -> Trial<HtmlCanvasElement> {
    #[cfg(feature = "phone")]
    let view = document
        .get_element_by_id("viewfinder")
        .ok_or("viewfinder")?;
    #[cfg(feature = "phone")]
    if let Some(existing) = view.first_element_child() {
        return Ok(existing.dyn_into::<HtmlCanvasElement>()?);
    }
    let canvas = document
        .create_element("canvas")?
        .dyn_into::<HtmlCanvasElement>()?;
    canvas.set_width(width);
    canvas.set_height(height);
    #[cfg(feature = "phone")]
    view.append_child(&canvas)?;
    Ok(canvas)
}

// Integer approximation of BT.601 luma with weights summing to 256.
fn grey([red, green, blue, _]: [u8; 4]) -> u8 {
    let weighted = 77 * u16::from(red) + 150 * u16::from(green) + 29 * u16::from(blue);
    weighted.to_be_bytes()[0]
}

#[cfg(feature = "phone")]
fn draw_strip(
    context: &CanvasRenderingContext2d,
    video: &HtmlVideoElement,
    width: f64,
    height: f64,
) -> Trial<()> {
    let source_width = f64::from(video.video_width());
    let source_height = f64::from(video.video_height());
    let scale = (source_width / width).min(source_height / height);
    if scale <= 0.0 {
        return Err("unavailable frame".into());
    }
    // The viewfinder and decoder share one centred crop.
    let crop_width = width * scale;
    let crop_height = height * scale;
    context.draw_image_with_html_video_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
        video,
        (source_width - crop_width) / 2.0,
        (source_height - crop_height) / 2.0,
        crop_width,
        crop_height,
        0.0,
        0.0,
        width,
        height,
    )
}
