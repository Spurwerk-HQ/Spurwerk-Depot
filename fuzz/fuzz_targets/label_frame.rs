// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Checks one synthetic H0-017 scanner frame with bounded greyscale changes.

#![no_main]

use std::borrow::Cow;
use std::sync::LazyLock;

use libfuzzer_sys::fuzz_target;
use spwk_depot_label_check::api::{
    self, Error, FRAME_HEIGHT, FRAME_WIDTH, Fixture, IDENTIFIER, Reading,
};

const MAX_PATCHES: usize = 16;
const PATCH_BYTES: usize = 5;

static QR: LazyLock<Result<Vec<u8>, Error>> = LazyLock::new(|| Fixture::Qr.frame());
static CODE_128: LazyLock<Result<Vec<u8>, Error>> = LazyLock::new(|| Fixture::Code128.frame());

fuzz_target!(|input: &[u8]| {
    let (&selector, edits) = input.split_first().unwrap_or((&b'Q', &[]));
    let (fixture, source) = if selector.is_multiple_of(2) {
        (Fixture::Code128, &*CODE_128)
    } else {
        (Fixture::Qr, &*QR)
    };
    assert!(
        source
            .as_deref()
            .is_ok_and(|base| check_frame(fixture, base, edits).is_ok()),
        "the synthetic label failed its frame contract"
    );
});

fn check_frame(fixture: Fixture, base: &[u8], edits: &[u8]) -> Result<(), Error> {
    let (patches, _) = edits.as_chunks::<PATCH_BYTES>();
    let mut pixels = Cow::Borrowed(base);
    for &patch in patches.iter().take(MAX_PATCHES) {
        paint(pixels.to_mut(), patch)?;
    }
    match (fixture, api::read_frame(&pixels)?) {
        (Fixture::Qr, Reading::Qr(payload)) | (Fixture::Code128, Reading::Code128(payload))
            if payload == IDENTIFIER.as_bytes() =>
        {
            Ok(())
        }
        (_, Reading::Unreadable) if !patches.is_empty() => Ok(()),
        _ => Err(Error::Readback),
    }
}

fn paint(pixels: &mut [u8], [x, y, width, height, grey]: [u8; PATCH_BYTES]) -> Result<(), Error> {
    let left = usize::from(x) * (FRAME_WIDTH - 1) / usize::from(u8::MAX);
    let top = usize::from(y) * (FRAME_HEIGHT - 1) / usize::from(u8::MAX);
    let right = (left + usize::from(width) + 1).min(FRAME_WIDTH);
    let (rows, remainder) = pixels.as_chunks_mut::<FRAME_WIDTH>();
    if !remainder.is_empty() || rows.len() != FRAME_HEIGHT {
        return Err(Error::Bounds);
    }
    for row in rows.iter_mut().skip(top).take(usize::from(height) + 1) {
        row.get_mut(left..right).ok_or(Error::Bounds)?.fill(grey);
    }
    Ok(())
}
