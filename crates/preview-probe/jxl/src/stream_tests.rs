// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Contract for both JPEG XL preview decoders.

fn fixture(length: u32) -> Vec<u8> {
    let mut stream = length.to_le_bytes().to_vec();
    stream.resize(
        stream.len() + usize::try_from(length).expect("fixture size"),
        42,
    );
    stream
}

#[test]
fn accepts_all_nine_fixtures_as_separate_jobs() {
    let mut total = 0;
    for (length, expected_side, expected_bytes) in [
        (189, 8, 192),
        (208, 256, 12_288),
        (867, 256, 12_288),
        (872, 256, 12_288),
        (931, 256, 12_288),
        (881, 256, 12_288),
        (1148, 256, 12_288),
        (789_602, 1024, 12_288),
        (218, 8, 192),
    ] {
        let stream = fixture(length);
        let output = super::preview(stream.as_slice(), |bytes, side| {
            assert_eq!(bytes, &stream[4..]);
            assert_eq!(side, expected_side);
            Ok(vec![42; side * side * 3])
        })
        .expect("one complete fixture");
        assert_eq!(output.len(), expected_bytes);
        assert!(output.iter().all(|byte| *byte == 42));
        total += output.len();
    }
    assert_eq!(total, 86_400);
}

#[test]
fn invalid_lengths_and_truncation_stop_before_the_decoder() {
    let complete = fixture(189);
    for end in 0..complete.len() {
        assert!(super::preview(&complete[..end], |_, _| panic!("partial frame")).is_err());
    }
    for length in [1, 188, 190, 789_603] {
        assert!(super::preview(fixture(length).as_slice(), |_, _| panic!("unknown size")).is_err());
    }
    for length in [0_u32, u32::MAX] {
        assert!(super::preview(&length.to_le_bytes()[..], |_, _| panic!("unknown size")).is_err());
    }
}

#[test]
fn trailing_data_and_sibling_frames_stop_before_the_decoder() {
    let mut stream = fixture(189);
    let sibling = fixture(218);
    for byte in sibling {
        stream.push(byte);
        assert!(super::preview(stream.as_slice(), |_, _| panic!("extra data")).is_err());
    }
}

#[test]
fn refuses_a_failed_or_incomplete_decode() {
    let stream = fixture(189);
    assert!(super::preview(stream.as_slice(), |_, _| Err("failed frame".into())).is_err());
    assert!(super::preview(stream.as_slice(), |_, _| Ok(vec![0; 191])).is_err());
}
