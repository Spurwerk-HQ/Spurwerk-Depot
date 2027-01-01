// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Resource preflight for flat greyscale JPEGs in a disposable Linux worker.

use std::fs;
use std::io::Write;

use spwk_depot_preview_policy::api::{Bytes, Pixels, UploadLimits, UploadRefusal};

use crate::Trial;
use crate::codec::{self, Effort};
use crate::frame::Frame;
use crate::{fixture, measure, report, retention};

const MEMORY: Bytes = Bytes(256 * 1024 * 1024);
const PHOTO: Frame = Frame::new(20_000, 10_000);
const MAXIMUM: Frame = Frame::new(25_000, 10_000);
const EXCESS: Frame = Frame::new(25_001, 10_000);

#[derive(Debug, Eq, PartialEq)]
enum Admission {
    Fits,
    Coefficients(Bytes),
    PixelRefusal,
}

fn preflight(frame: Frame, size: usize, memory: Bytes) -> Trial<Admission> {
    let width = Pixels(u64::from(frame.width));
    let height = Pixels(u64::from(frame.height));
    match UploadLimits::default().check_photo(Bytes(u64::try_from(size)?), width, height) {
        Ok(()) => {}
        Err(UploadRefusal::PhotoPixels { .. }) => return Ok(Admission::PixelRefusal),
        Err(other) => return Err(other.into()),
    }
    let required = frame.coefficient_bytes()?;
    if required >= memory {
        return Ok(Admission::Coefficients(required));
    }
    Ok(Admission::Fits)
}

fn memory_limit(maximum: &str, swap: &str) -> Trial {
    let maximum = maximum.trim_ascii();
    if !maximum.bytes().all(|byte| byte.is_ascii_digit())
        || maximum.parse::<u64>()? != MEMORY.0
        || swap.trim_ascii() != "0"
    {
        return Err("expected the JPEG worker memory limit with swap disabled".into());
    }
    Ok(())
}

pub(super) fn run(out: &mut impl Write) -> Trial {
    memory_limit(
        &fs::read_to_string("/sys/fs/cgroup/memory.max")?,
        &fs::read_to_string("/sys/fs/cgroup/memory.swap.max")?,
    )?;
    writeln!(out, "preflight memory_max={}", MEMORY.0)?;
    let control = Frame::new(8, 8);
    let tiny = fixture::flat(control)?;
    if preflight(control, tiny.len(), MEMORY)? != Admission::Fits {
        return Err("small JPEG failed the memory preflight".into());
    }
    let (file, observations) = codec::run("tiny", tiny, Effort::Nine)?;
    if file.original != file.recovered || report::selected(&file)?.is_some() {
        return Err("expected an exact reconstruction without a saving".into());
    }
    report::observation(out, &file, &observations)?;
    cases(out, |original| {
        let directory = codec::stage("limited", original)?;
        retention::verify_original(&directory, original)
    })?;
    measure::write(out)
}

pub(super) fn cases(out: &mut impl Write, mut verify: impl FnMut(&[u8]) -> Trial) -> Trial {
    let mut retained = |frame: Frame| -> Trial<Vec<u8>> {
        let original = fixture::flat(frame)?;
        let Admission::Coefficients(bytes) = preflight(frame, original.len(), MEMORY)? else {
            return Err("expected an eligible JPEG above the coefficient budget".into());
        };
        verify(&original)?;
        writeln!(
            out,
            "jpeg pixels={} original={} coefficient_bytes={} result=limit-exceeded",
            frame.pixels().0,
            original.len(),
            bytes.0,
        )?;
        Ok(original)
    };
    let photo = retained(PHOTO)?;
    let maximum = retained(MAXIMUM)?;
    let excess = fixture::flat(EXCESS)?;
    if preflight(EXCESS, excess.len(), MEMORY)? != Admission::PixelRefusal {
        return Err("expected a refusal above the upload pixel ceiling".into());
    }
    writeln!(
        out,
        "jpeg pixels={} original={} result=pixel-refusal",
        EXCESS.pixels().0,
        excess.len(),
    )?;
    report::limited(out, [&photo, &maximum])
}

#[cfg(test)]
mod tests {
    use spwk_depot_preview_policy::api::Bytes;

    use super::{Admission, EXCESS, Frame, MAXIMUM, PHOTO};
    use crate::fixture;

    #[test]
    fn preflight_requires_the_pinned_memory_ceiling_and_zero_swap() {
        super::memory_limit("268435456\n", "0\n").unwrap();
        for maximum in [
            "",
            "max",
            "0",
            "268435455",
            "268435457",
            "+268435456",
            "268435456\n0",
        ] {
            assert!(super::memory_limit(maximum, "0").is_err(), "{maximum}");
        }
        for swap in ["", "max", "1", "0\n0"] {
            assert!(super::memory_limit("268435456", swap).is_err(), "{swap}");
        }
    }

    #[test]
    fn charge_includes_partial_blocks_and_requires_space_for_the_worker() {
        let frame = Frame::new(9, 17);
        let fixture = fixture::flat(frame).unwrap();
        for memory in [767, 768] {
            assert_eq!(
                super::preflight(frame, fixture.len(), Bytes(memory)).unwrap(),
                Admission::Coefficients(Bytes(768))
            );
        }
        assert_eq!(
            super::preflight(frame, fixture.len(), super::MEMORY).unwrap(),
            Admission::Fits
        );
    }

    #[test]
    fn flat_jpegs_encode_the_exact_canvas_and_all_padded_blocks() {
        assert_eq!(
            fixture::flat(Frame::new(8, 8)).unwrap(),
            fixture::tiny().unwrap()
        );
        for (frame, width, end) in [
            (PHOTO, 20_000_u16, 0),
            (MAXIMUM, 25_000, 0x0f),
            (EXCESS, 25_001, 0),
        ] {
            let bytes = fixture::flat(frame).unwrap();
            let start = bytes.windows(2).position(|m| m == [0xff, 0xc0]).unwrap();
            assert_eq!(&bytes[start + 5..start + 7], &10_000_u16.to_be_bytes());
            assert_eq!(&bytes[start + 7..start + 9], &width.to_be_bytes());
            let scan = bytes.windows(2).position(|m| m == [0xff, 0xda]).unwrap();
            let data = &bytes[scan + 10..];
            assert!(data.ends_with(&[end, 0xff, 0xd9]));
            assert!(data[..data.len() - 3].iter().all(|&b| b == 0));
        }
    }

    #[test]
    fn failed_original_readback_never_earns_a_storage_report() {
        let mut output = Vec::new();
        assert!(super::cases(&mut output, |_| Err("readback mismatch".into())).is_err());
        assert_eq!(output.as_slice(), b"");
    }
}
