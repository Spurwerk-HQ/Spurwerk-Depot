// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Contract for both JPEG XL preview decoders.

use super::{MAX_INPUT, SIDES, Trial, previews};

fn frame(bytes: &[u8], side: usize) -> Trial<Vec<u8>> {
    if bytes != [42] {
        return Err("unexpected test frame".into());
    }
    Ok(vec![0; side * side * 3])
}

#[test]
fn emits_only_nine_reduced_rgb_frames() {
    let stream = [1, 0, 0, 0, 42].repeat(SIDES.len());
    let mut count = 0;
    let output = previews(&stream[..], |bytes, side| {
        assert_eq!(bytes, [42]);
        assert_eq!(side, SIDES[count]);
        count += 1;
        frame(bytes, side)
    })
    .unwrap();
    assert_eq!(count, 9);
    assert_eq!(output.len(), 86_400);
}

#[test]
fn invalid_lengths_and_truncation_stop_before_the_decoder() {
    let oversized = u32::try_from(MAX_INPUT + 1).unwrap().to_le_bytes();
    for stream in [&[][..], &[0; 4], &[1, 0, 0], &[2, 0, 0, 0, 42], &oversized] {
        assert!(previews(stream, |_, _| panic!("unverified frame")).is_err());
    }
}

#[test]
fn refuses_missing_extra_and_failed_frames_without_returning_a_partial_result() {
    let mut stream = [1, 0, 0, 0, 42].repeat(SIDES.len() - 1);
    assert!(previews(&stream[..], frame).is_err());
    stream.extend([1, 0, 0, 0, 43]);
    assert!(previews(&stream[..], frame).is_err());
    stream.push(1);
    assert!(previews(&stream[..], frame).is_err());
}
