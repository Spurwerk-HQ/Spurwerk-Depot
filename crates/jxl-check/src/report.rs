// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! One set of storage totals per effort level.

use std::io::Write;

use spwk_depot_media_study::api::{
    self, Attempt, Bytes, FixtureId, InventoryId, Limits, Outcome, Report, Sample,
};

use crate::Trial;
use crate::codec::Files;

pub(super) const CONTROL: &[u8] = b"P5\n2 1\n255\n\x00\xff";
// One representation discriminator followed by space for a 32-byte digest.
const EXTRA_BYTES: usize = 1 + 32;
pub(super) const PREFIX: [u8; EXTRA_BYTES] = {
    let mut prefix = [0; EXTRA_BYTES];
    prefix[0] = 1;
    prefix
};
const LIMITS: Limits = Limits {
    samples: 32,
    bytes_per_buffer: Bytes(1024 * 1024),
};
const INVENTORY: InventoryId = InventoryId(1);

fn sample(fixture: FixtureId, file: &Files) -> Sample<'_> {
    Sample {
        inventory: INVENTORY,
        fixture,
        original: &file.original,
        attempt: Attempt::Reconstructed {
            payload: &file.payload,
            overhead: Bytes(PREFIX.len() as u64),
            restored: &file.recovered,
        },
        measurements: None,
    }
}

pub(super) fn selected(file: &Files) -> Trial<Option<&[u8]>> {
    let report = api::evaluate(&[sample(FixtureId(1), file)], LIMITS)?;
    Ok((report.totals(Outcome::Accepted).files() == 1).then_some(file.payload.as_slice()))
}

pub(super) fn backup(file: &Files) -> Trial<&[u8]> {
    selected(file)?.ok_or_else(|| "no verified storage saving for the recovery trial".into())
}

pub(super) fn summarise(files: &[Files]) -> Trial<Report> {
    let mut samples = Vec::new();
    for (number, file) in files.iter().enumerate() {
        let fixture = FixtureId(u64::try_from(number)? + 1);
        samples.push(sample(fixture, file));
    }
    samples.push(*samples.first().ok_or("no JPEGs in this run")?);
    samples.push(Sample {
        inventory: INVENTORY,
        fixture: FixtureId(0),
        original: CONTROL,
        attempt: Attempt::Control,
        measurements: None,
    });
    Ok(api::evaluate(&samples, LIMITS)?)
}

pub(super) fn retained(unsupported: &[u8], interrupted: &[u8]) -> Trial<Report> {
    let samples = [
        Sample {
            inventory: INVENTORY,
            fixture: FixtureId(1),
            original: unsupported,
            attempt: Attempt::Unsupported,
            measurements: None,
        },
        Sample {
            inventory: INVENTORY,
            fixture: FixtureId(2),
            original: interrupted,
            attempt: Attempt::Interrupted,
            measurements: None,
        },
    ];
    Ok(api::evaluate(&samples, LIMITS)?)
}

pub(super) fn write(out: &mut impl Write, report: &Report) -> Trial {
    for (name, totals) in [
        ("eligible", report.eligible),
        ("collection", report.collection),
        ("accepted", report.totals(Outcome::Accepted)),
        ("no-saving", report.totals(Outcome::NoSaving)),
        ("mismatch", report.totals(Outcome::Mismatch)),
        ("control", report.totals(Outcome::Control)),
        ("unsupported", report.totals(Outcome::Unsupported)),
        ("interrupted", report.totals(Outcome::Interrupted)),
        ("limit-exceeded", report.totals(Outcome::LimitExceeded)),
        ("refused", report.totals(Outcome::Refused)),
        ("empty-payload", report.totals(Outcome::EmptyPayload)),
    ] {
        writeln!(
            out,
            "{name} files={} original={} stored={} saved={}",
            totals.files(),
            totals.original().0,
            totals.stored().0,
            totals.saved().0,
        )?;
    }
    writeln!(out, "duplicates={}", report.duplicate_references)?;
    Ok(())
}
