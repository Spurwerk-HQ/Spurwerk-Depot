// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Synthetic boundaries for individual attachments.

use spwk_depot_preview_policy::api::{Bytes, Pixels, UploadLimits, UploadRefusal};

#[test]
fn accepts_a_two_hundred_megapixel_photo_and_inclusive_defaults() {
    let limits = UploadLimits::default();
    let maximum_photo = Bytes(268_435_456);
    let maximum_document = Bytes(104_857_600);
    assert_eq!(limits.photo_size, maximum_photo);
    assert_eq!(limits.photo_pixels, Pixels(250_000_000));
    assert_eq!(limits.document_size, maximum_document);
    for width in [Pixels(20_000), Pixels(25_000)] {
        assert_eq!(
            limits.check_photo(maximum_photo, width, Pixels(10_000)),
            Ok(())
        );
    }
    assert_eq!(limits.check_document(maximum_document), Ok(()));
}

#[test]
fn rejects_one_extra_byte_or_pixel_at_the_defaults() {
    let limits = UploadLimits::default();
    let extra_pixel = Pixels(limits.photo_pixels.0 + 1);
    assert_eq!(
        limits.check_photo(Bytes(268_435_457), Pixels(25_000), Pixels(10_000)),
        Err(UploadRefusal::PhotoSize {
            limit: limits.photo_size
        })
    );
    assert_eq!(
        limits.check_photo(limits.photo_size, extra_pixel, Pixels(1)),
        Err(UploadRefusal::PhotoPixels {
            limit: limits.photo_pixels
        })
    );
    assert_eq!(
        limits.check_document(Bytes(104_857_601)),
        Err(UploadRefusal::DocumentSize {
            limit: limits.document_size
        })
    );
}

#[test]
fn checks_custom_limits_independently_for_each_upload() {
    let limits = UploadLimits {
        photo_size: Bytes(20),
        photo_pixels: Pixels(15),
        document_size: Bytes(10),
    };
    assert_eq!(
        limits.check_photo(Bytes(21), Pixels(5), Pixels(3)),
        Err(UploadRefusal::PhotoSize { limit: Bytes(20) })
    );
    assert_eq!(
        limits.check_photo(Bytes(20), Pixels(4), Pixels(4)),
        Err(UploadRefusal::PhotoPixels { limit: Pixels(15) })
    );
    assert_eq!(
        limits.check_document(Bytes(11)),
        Err(UploadRefusal::DocumentSize { limit: Bytes(10) })
    );
    assert_eq!(limits.check_photo(Bytes(20), Pixels(5), Pixels(3)), Ok(()));
    assert_eq!(limits.check_document(Bytes(10)), Ok(()));
}

#[test]
fn rejects_empty_or_unrepresentable_input_without_wrapping() {
    let limits = UploadLimits::default();
    let small = Bytes(1);
    let pixel = Pixels(1);
    assert_eq!(limits.check_document(Bytes(0)), Err(UploadRefusal::Empty));
    assert_eq!(
        limits.check_photo(Bytes(0), pixel, pixel),
        Err(UploadRefusal::Empty)
    );
    for (width, height) in [(Pixels(0), pixel), (pixel, Pixels(0))] {
        assert_eq!(
            limits.check_photo(small, width, height),
            Err(UploadRefusal::EmptyDimension)
        );
    }
    assert_eq!(
        limits.check_photo(small, Pixels(1 << 63), Pixels(2)),
        Err(UploadRefusal::PixelCountOverflow)
    );
}
