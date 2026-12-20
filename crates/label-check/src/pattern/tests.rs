// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Checks for the synthetic print geometry and independently decoded identifiers.

use anyd::Symbology;

use super::Pattern;
use crate::api::{Capture, Decision, FRAME_HEIGHT, FRAME_WIDTH, Visibility};

#[test]
fn qr_has_four_clear_modules_on_each_side() {
    let code = Pattern::qr().unwrap();
    assert_eq!((code.width, code.height), (232, 232));
    let pixels = code.pixels().unwrap();
    let rows: Vec<_> = pixels.chunks_exact(code.width).collect();
    for (y, row) in rows.iter().enumerate() {
        for (x, value) in row.iter().enumerate() {
            if !(32..200).contains(&x) || !(32..200).contains(&y) {
                assert_eq!(*value, 255);
            }
        }
    }
    assert_eq!(rows[32][32], 0);
    assert_eq!(rows[32][199], 0);
    assert_eq!(rows[199][32], 0);
    code.verify(Symbology::QrCode).unwrap();
}

#[test]
fn code_128_preserves_the_leading_zero_and_both_quiet_zones() {
    let code = Pattern::code128().unwrap();
    assert_eq!((code.width, code.height), (660, 160));
    for row in code.pixels().unwrap().chunks_exact(code.width) {
        assert_eq!(row[..40], [255; 40]);
        assert_eq!(row[620..], [255; 40]);
        assert_eq!(row[40], 0);
        assert_eq!(row[619], 0);
    }
    code.verify(Symbology::Code128).unwrap();
}

#[test]
fn blank_or_misidentified_symbols_fail_the_trial() {
    let mut code = Pattern::qr().unwrap();
    assert!(code.verify(Symbology::Code128).is_err());
    code.ink.clear();
    assert!(code.verify(Symbology::QrCode).is_err());
}

#[test]
fn ink_may_not_wrap_into_the_next_row() {
    let mut code = Pattern::qr().unwrap();
    code.ink[0].x = code.width - 1;
    assert!(matches!(code.pixels(), Err(super::Error::Bounds)));
}

fn padded_frame(pattern: &Pattern) -> Vec<u8> {
    let mut buffer = vec![255; FRAME_WIDTH * FRAME_HEIGHT];
    let pixels = pattern.pixels().unwrap();
    let x = (FRAME_WIDTH - pattern.width) / 2;
    let y = (FRAME_HEIGHT - pattern.height) / 2;
    for (row, ink) in pixels.chunks_exact(pattern.width).enumerate() {
        let start = (y + row) * FRAME_WIDTH + x;
        buffer[start..start + ink.len()].copy_from_slice(ink);
    }
    buffer
}

#[test]
fn the_reader_can_wait_for_a_clear_frame_before_ending_capture() {
    let blank = vec![255; FRAME_WIDTH * FRAME_HEIGHT];
    assert!(matches!(
        crate::api::read_frame(&blank),
        Ok(crate::api::Reading::Unreadable)
    ));
    for pattern in [Pattern::qr().unwrap(), Pattern::code128().unwrap()] {
        let reading = crate::api::read_frame(&padded_frame(&pattern)).unwrap();
        let decision = Capture::started(|| {}).complete(reading, || Visibility::Permitted);
        assert_eq!(decision, Decision::Review("H0-017"));
    }
}

#[test]
fn either_video_symbol_stops_before_new_access_check() {
    for pattern in [Pattern::qr().unwrap(), Pattern::code128().unwrap()] {
        let frame = padded_frame(&pattern);
        for (access, expected) in [
            (Visibility::Permitted, Decision::Review("H0-017")),
            (Visibility::Denied, Decision::Unavailable),
        ] {
            let stopped = std::cell::Cell::new(false);
            let capture = Capture::started(|| stopped.set(true));
            let result = capture.complete_frame(&frame, || {
                assert!(stopped.get());
                access
            });
            assert_eq!(result.unwrap(), expected);
            assert!(stopped.get());
        }
    }
}

#[test]
fn blank_and_wrong_size_frames_stop_without_a_lookup() {
    let length = FRAME_WIDTH * FRAME_HEIGHT;
    for size in [0, length - 1, length, length + 1] {
        let mut stopped = false;
        let capture = Capture::started(|| stopped = true);
        let result = capture.complete_frame(&vec![255; size], || panic!("unexpected lookup"));
        assert!(stopped);
        if size == length {
            assert_eq!(result.unwrap(), Decision::ManualEntry);
        } else {
            assert!(matches!(result, Err(super::Error::Bounds)));
        }
    }
}
