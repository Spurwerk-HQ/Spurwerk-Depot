// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Incremental admission of synthetic attachment streams.

use std::io::{self, Read};

use spwk_depot_preview_policy::api::{Bytes, Pixels, UploadLimits, UploadRefusal};

#[test]
fn accepts_full_streams_and_stops_at_the_first_excess_byte() {
    let limits = UploadLimits::default();
    check_boundary(
        limits.photo_size,
        |size| limits.check_photo(size, Pixels(20_000), Pixels(10_000)),
        UploadRefusal::PhotoSize {
            limit: limits.photo_size,
        },
    );
    check_boundary(
        limits.document_size,
        |size| limits.check_document(size),
        UploadRefusal::DocumentSize {
            limit: limits.document_size,
        },
    );
}

fn check_boundary(
    limit: Bytes,
    check: impl Fn(Bytes) -> Result<(), UploadRefusal>,
    refusal: UploadRefusal,
) {
    let exact = io::repeat(0).take(limit.0);
    let admitted = read_attachment(exact, limit, &check);
    assert!(
        matches!(admitted, Ok(size) if size == limit),
        "{admitted:?}"
    );

    let mut over = io::repeat(0).take(limit.0 + 2);
    let result = read_attachment(&mut over, limit, check);
    assert!(
        matches!(result, Err(Failure::Refused(reason)) if reason == refusal),
        "{result:?}"
    );
    assert_eq!(over.limit(), 1, "the second excess byte must stay unread");
}

#[test]
fn combines_short_reads_at_a_configured_limit() {
    let limits = UploadLimits {
        document_size: Bytes(5),
        ..UploadLimits::default()
    };
    let stream = b"ab".as_slice().chain(b"cde".as_slice());
    let size = read_attachment(stream, limits.document_size, |size| {
        limits.check_document(size)
    })
    .expect("both fragments together fit");
    assert_eq!(size, limits.document_size);
}

#[test]
fn rejects_empty_streams() {
    let limits = UploadLimits::default();
    let result = read_attachment(io::empty(), limits.document_size, |size| {
        limits.check_document(size)
    });
    assert!(matches!(
        result,
        Err(Failure::Refused(UploadRefusal::Empty))
    ));
}

#[test]
fn stops_on_a_pixel_refusal_before_reading_the_next_fragment() {
    let limits = UploadLimits::default();
    let mut tail = io::repeat(0).take(1);
    let stream = b"x".as_slice().chain(&mut tail);
    let result = read_attachment(stream, limits.photo_size, |size| {
        limits.check_photo(size, Pixels(limits.photo_pixels.0 + 1), Pixels(1))
    });
    assert!(matches!(
        result,
        Err(Failure::Refused(UploadRefusal::PhotoPixels { limit })) if limit == limits.photo_pixels
    ));
    assert_eq!(tail.limit(), 1);
}

#[test]
fn a_read_error_at_the_limit_cannot_confirm_end_of_input() {
    let limits = UploadLimits {
        document_size: Bytes(3),
        ..UploadLimits::default()
    };
    let stream = b"abc".as_slice().chain(FailedRead);
    let result = read_attachment(stream, limits.document_size, |size| {
        limits.check_document(size)
    });
    assert!(matches!(
        result,
        Err(Failure::Read(error)) if error.kind() == io::ErrorKind::UnexpectedEof
    ));
}

struct FailedRead;

impl Read for FailedRead {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        Err(io::ErrorKind::UnexpectedEof.into())
    }
}

#[test]
fn rejects_an_unrepresentable_probe_before_reading() {
    let limits = UploadLimits {
        document_size: Bytes(u64::MAX),
        ..UploadLimits::default()
    };
    let mut stream = io::repeat(0).take(1);
    let result = read_attachment(&mut stream, limits.document_size, |size| {
        limits.check_document(size)
    });
    assert!(matches!(result, Err(Failure::ProbeOverflow)));
    assert_eq!(stream.limit(), 1);
}

#[derive(Debug)]
enum Failure {
    ProbeOverflow,
    Read(io::Error),
    Refused(UploadRefusal),
}

fn read_attachment(
    input: impl Read,
    limit: Bytes,
    check: impl Fn(Bytes) -> Result<(), UploadRefusal>,
) -> Result<Bytes, Failure> {
    const BUFFER_BYTES: usize = 8 * 1024;
    // Leave room for one byte to distinguish an exact fit from a truncated stream.
    let budget = limit.0.checked_add(1).ok_or(Failure::ProbeOverflow)?;
    let mut source = input.take(budget);
    let mut buffer = [0; BUFFER_BYTES];
    loop {
        let read = source.read(&mut buffer).map_err(Failure::Read)?;
        let size = Bytes(budget - source.limit());
        check(size).map_err(Failure::Refused)?;
        if read == 0 {
            return Ok(size);
        }
    }
}
