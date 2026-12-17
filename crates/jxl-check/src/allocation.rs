// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Physical file allocations for the two synthetic storage choices.

use std::io::Write;

use crate::codec::{self, Effort, Files};
use crate::{Trial, fixture, report};

pub(super) fn run(out: &mut impl Write) -> Trial {
    for (number, effort) in [(5, Effort::Five), (7, Effort::Seven), (9, Effort::Nine)] {
        let mut files = Vec::new();
        for (name, original) in fixture::catalogue()? {
            let (file, _) = codec::run(name, original, effort)?;
            if file.original != file.recovered {
                return Err("unverified JPEG in allocation trial".into());
            }
            files.push(file);
        }
        compare(&files, number, out, allocated)?;
    }
    Ok(())
}

#[derive(Clone, Copy, Default)]
struct Allocation {
    original: u64,
    stored: u64,
}

impl Allocation {
    fn include(&mut self, original: u64, stored: u64) -> Trial {
        self.original = self
            .original
            .checked_add(original)
            .ok_or("baseline allocation overflow")?;
        self.stored = self
            .stored
            .checked_add(stored)
            .ok_or("selected allocation overflow")?;
        Ok(())
    }
}

fn compare(
    files: &[Files],
    effort: u8,
    out: &mut impl Write,
    mut measure: impl FnMut(&[u8], &[u8]) -> Trial<u64>,
) -> Trial {
    let totals = report::summarise(files)?;
    let mut eligible = Allocation::default();
    for file in files {
        let original = measure(&[], &file.original)?;
        let stored = match report::selected(file)? {
            Some(payload) => measure(&report::PREFIX, payload)?,
            None => measure(&[], &file.original)?,
        };
        eligible.include(original, stored)?;
    }

    let mut collection = eligible;
    let baseline = measure(&[], report::CONTROL)?;
    collection.include(baseline, measure(&[], report::CONTROL)?)?;
    for (scope, logical, actual) in [
        ("eligible", totals.eligible, eligible),
        ("collection", totals.collection, collection),
    ] {
        let saved = i128::from(actual.original) - i128::from(actual.stored);
        writeln!(
            out,
            "allocation effort={effort} scope={scope} files={} original={} stored={} \
             allocated_original={} allocated_stored={} allocated_saved={saved}",
            logical.files(),
            logical.original().0,
            logical.stored().0,
            actual.original,
            actual.stored
        )?;
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn allocated(prefix: &[u8], data: &[u8]) -> Trial<u64> {
    use std::fs;
    use std::os::unix::fs::MetadataExt as _;

    const PATH: &str = "/work/allocation.bin";
    let mut file = fs::File::create_new(PATH)?;
    file.write_all(prefix)?;
    file.write_all(data)?;
    file.sync_all()?;
    let blocks = file.metadata()?.blocks();
    drop(file);
    let stored = fs::read(PATH)?;
    fs::remove_file(PATH)?;
    if stored.strip_prefix(prefix) != Some(data) {
        return Err("allocation readback changed".into());
    }
    crate::measure::allocated_bytes([blocks])
}

#[cfg(not(target_os = "linux"))]
fn allocated(_: &[u8], _: &[u8]) -> Trial<u64> {
    Err("allocation measurement requires the isolated Linux worker".into())
}

#[cfg(test)]
mod tests {
    use super::{Files, compare};

    #[test]
    fn measures_one_prefixed_candidate_per_distinct_accepted_file() {
        let cases = [
            Files::new("win", vec![1; 100], vec![2; 60], vec![1; 100]),
            Files::new("tie", vec![3; 100], vec![4; 67], vec![3; 100]),
        ];
        let mut measured = Vec::new();
        let mut output = Vec::new();
        compare(&cases, 5, &mut output, |prefix, bytes| {
            measured.push([prefix, bytes].concat());
            Ok(4096)
        })
        .unwrap();
        let control = b"P5\n2 1\n255\n\x00\xff";
        let mut selected = vec![1];
        selected.extend([0; 32]);
        selected.extend([2; 60]);
        assert_eq!(
            measured,
            [
                vec![1; 100],
                selected,
                vec![3; 100],
                vec![3; 100],
                control.to_vec(),
                control.to_vec()
            ]
        );
        assert_eq!(
            String::from_utf8(output).unwrap(),
            concat!(
                "allocation effort=5 scope=eligible files=2 original=200 stored=193 ",
                "allocated_original=8192 allocated_stored=8192 allocated_saved=0\n",
                "allocation effort=5 scope=collection files=3 original=213 stored=206 ",
                "allocated_original=12288 allocated_stored=12288 allocated_saved=0\n"
            )
        );
    }

    #[test]
    fn reports_negative_physical_savings_independently_of_logical_savings() {
        let file = Files::new("win", vec![1; 100], vec![2; 60], vec![1; 100]);
        let mut output = Vec::new();
        compare(&[file], 9, &mut output, |prefix, _| {
            Ok(if prefix.is_empty() { 4096 } else { 8192 })
        })
        .unwrap();
        let lines = String::from_utf8(output).unwrap();
        assert_eq!(lines.matches("allocated_saved=-4096").count(), 2);
    }

    #[test]
    fn failed_comparison_or_overflow_cannot_emit_a_report() {
        let file = Files::new("win", vec![1; 100], vec![2; 60], vec![1; 100]);
        let mut output = Vec::new();
        let files = [file];
        assert!(
            compare(&files, 7, &mut output, |_, _| Err(
                "measurement failed".into()
            ))
            .is_err()
        );
        assert!(compare(&files, 7, &mut output, |_, _| Ok(u64::MAX)).is_err());
        assert_eq!(output.as_slice(), b"");
    }
}
