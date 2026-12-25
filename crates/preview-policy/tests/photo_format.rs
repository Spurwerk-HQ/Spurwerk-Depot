// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Decoder availability changes HEIC presentation without relaxing upload limits.

use spwk_depot_preview_policy::api::{
    Bytes, HevcDecoder, PhotoFormat, Pixels, PreviewPlan, UploadLimits, UploadRefusal,
};

#[test]
fn only_heic_can_use_a_placeholder_without_hevc() {
    let limits = UploadLimits::default();
    let plan = |format: PhotoFormat, decoder| {
        format.preview(
            &limits,
            limits.photo_size,
            Pixels(25_000),
            Pixels(10_000),
            decoder,
        )
    };
    assert_eq!(
        plan(PhotoFormat::Heic, HevcDecoder::Absent),
        Ok(PreviewPlan::HeicPlaceholder)
    );
    for format in [
        PhotoFormat::Avif,
        PhotoFormat::Bmp,
        PhotoFormat::Gif,
        PhotoFormat::Jpeg,
        PhotoFormat::JpegXl,
        PhotoFormat::Png,
        PhotoFormat::Tiff,
        PhotoFormat::WebP,
    ] {
        for decoder in [HevcDecoder::Absent, HevcDecoder::Available] {
            assert_eq!(plan(format, decoder), Ok(PreviewPlan::RequireWorker));
        }
    }
    assert_eq!(
        plan(PhotoFormat::Heic, HevcDecoder::Available),
        Ok(PreviewPlan::RequireWorker)
    );
}

#[test]
fn missing_hevc_never_hides_an_upload_refusal() {
    let limits = UploadLimits::default();
    let first = Pixels(1);
    for (size, width, height, refusal) in [
        (Bytes(0), first, first, UploadRefusal::Empty),
        (Bytes(1), Pixels(0), first, UploadRefusal::EmptyDimension),
        (
            Bytes(1),
            Pixels(u64::MAX),
            Pixels(2),
            UploadRefusal::PixelCountOverflow,
        ),
        (
            Bytes(1),
            Pixels(limits.photo_pixels.0 + 1),
            first,
            UploadRefusal::PhotoPixels {
                limit: limits.photo_pixels,
            },
        ),
        (
            Bytes(limits.photo_size.0 + 1),
            first,
            first,
            UploadRefusal::PhotoSize {
                limit: limits.photo_size,
            },
        ),
    ] {
        assert_eq!(
            PhotoFormat::Heic.preview(&limits, size, width, height, HevcDecoder::Absent),
            Err(refusal)
        );
    }
}
