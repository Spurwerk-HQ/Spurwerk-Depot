// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Match the two synthetic verifier reports to the signed lists and their payloads.

use super::{Failure, Refusal, release};
use crate::inventory::File;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Algorithm {
    Sha256,
    Sha3_512,
}

/// Successful verifier output in manifest order, with fixture bytes standing in for digests.
#[derive(Clone, Copy)]
pub(super) struct Report<'a> {
    algorithm: Algorithm,
    source: File<'a>,
    entries: &'a [File<'a>],
}

pub(super) fn reports() -> [Result<Report<'static>, Failure>; 2] {
    let [sha256, sha3, entries @ ..] = release::FILES else {
        panic!("missing checksum fixtures");
    };
    [(Algorithm::Sha256, sha256), (Algorithm::Sha3_512, sha3)].map(|(algorithm, source)| {
        Ok(Report {
            algorithm,
            source: *source,
            entries,
        })
    })
}

pub(super) fn verify(
    reports: [Result<Report<'_>, Failure>; 2],
    files: &[File<'_>],
) -> Result<(), Refusal> {
    let [sha256, sha3, entries @ ..] = files else {
        return Err(Refusal::Coverage);
    };
    let expected = [(Algorithm::Sha256, sha256), (Algorithm::Sha3_512, sha3)];
    for ((algorithm, source), result) in expected.into_iter().zip(reports) {
        let report = result.map_err(|reason| Refusal::Checksum(algorithm, reason))?;
        if report.algorithm != algorithm || report.source != *source || report.entries != entries {
            return Err(Refusal::Listing(algorithm));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Algorithm, Report};
    use crate::inventory::File;
    use crate::inventory::proof_set::{Refusal, release};

    fn rejected(changed: Report<'_>, index: usize, expected: Algorithm) {
        let mut reports = super::reports();
        reports[index] = Ok(changed);
        assert_eq!(
            super::verify(reports, release::FILES),
            Err(Refusal::Listing(expected))
        );
    }

    #[test]
    fn the_source_bytes_and_the_algorithm_both_matter() {
        let [first, second] = super::reports().map(Result::unwrap);
        for (index, report, other) in [(0, first, second), (1, second, first)] {
            let algorithm = report.algorithm;
            rejected(
                Report {
                    algorithm: other.algorithm,
                    ..report
                },
                index,
                algorithm,
            );
            rejected(
                Report {
                    source: other.source,
                    ..report
                },
                index,
                algorithm,
            );
            let mut source = report.source;
            source.bytes = b"changed";
            rejected(Report { source, ..report }, index, algorithm);
        }
    }

    #[test]
    fn both_lists_cover_every_other_asset_once() {
        for (index, report) in super::reports().map(Result::unwrap).into_iter().enumerate() {
            assert_eq!(report.entries.len(), 19);
            let check = |entries: &[File<'_>]| {
                rejected(Report { entries, ..report }, index, report.algorithm);
            };
            for (position, file) in report.entries.iter().enumerate() {
                let mut entries = report.entries.to_vec();
                entries.remove(position);
                check(&entries);
                entries.insert(position, *file);
                entries[position].bytes = b"unexpected payload";
                check(&entries);
                entries[position] = *file;
                entries[position].name = "unexpected";
                check(&entries);
                entries[position] = report.entries[(position + 1) % entries.len()];
                check(&entries);
            }
            for checksum in &release::FILES[..2] {
                let mut entries = report.entries.to_vec();
                entries.push(*checksum);
                check(&entries);
            }
        }
    }
}
