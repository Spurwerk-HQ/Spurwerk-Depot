// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Camera lifecycle and manual entry checks with synthetic input only.

use std::cell::Cell;

use spwk_depot_label_check::api::{self, Capture, Decision, Reading, Visibility};

const PAYLOAD: &[u8] = b"04270361589204617385";
const NUMBER: &str = "H0-017";

#[test]
fn stops_capture_before_authorising_each_reading() {
    for reading in [Reading::Qr(PAYLOAD), Reading::Code128(PAYLOAD)] {
        let stops = Cell::new(0);
        let capture = Capture::started(|| stops.set(stops.get() + 1));
        assert_eq!(stops.get(), 0);
        let result = capture.complete(reading, || {
            assert_eq!(stops.get(), 1);
            Visibility::Permitted
        });
        assert_eq!(stops.get(), 1);
        assert_eq!(result, Decision::Review(NUMBER));
    }
}

#[test]
fn leaving_or_interrupting_capture_releases_tracks_once() {
    let stops = Cell::new(0);
    let start = || Capture::started(|| stops.set(stops.get() + 1));
    drop(start());
    assert_eq!(stops.get(), 1);
    let result = start().complete(Reading::Unreadable, || panic!("no lookup on failure"));
    assert_eq!(result, Decision::ManualEntry);
    assert_eq!(stops.get(), 2);
}

#[test]
fn a_keyboard_reader_and_the_printed_number_both_require_access() {
    for input in [NUMBER.as_bytes(), PAYLOAD] {
        assert_eq!(
            api::submit(input, || Visibility::Permitted),
            Decision::Review(NUMBER)
        );
        assert_eq!(
            api::submit(input, || Visibility::Denied),
            Decision::Unavailable
        );
    }
    let revoked =
        Capture::started(|| {}).complete(Reading::Code128(PAYLOAD), || Visibility::Denied);
    assert_eq!(revoked, Decision::Unavailable);
}

#[test]
fn scanned_urls_ambiguous_values_and_lost_zeroes_never_select_a_box() {
    for input in [
        &b"https://example.invalid"[..],
        &PAYLOAD[1..],
        b"",
        b"H0-017\n",
        &[0; 4096],
    ] {
        assert_eq!(
            api::submit(input, || Visibility::Permitted),
            Decision::Unavailable
        );
        let capture = Capture::started(|| {});
        assert_eq!(
            capture.complete(Reading::Qr(input), || Visibility::Permitted),
            Decision::Unavailable
        );
    }
    let capture = Capture::started(|| {});
    assert_eq!(
        capture.complete(Reading::Code128(NUMBER.as_bytes()), || {
            Visibility::Permitted
        }),
        Decision::Unavailable
    );
}
