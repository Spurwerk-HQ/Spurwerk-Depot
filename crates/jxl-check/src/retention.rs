// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Two failed import paths for fixed read-only originals.

use std::fs;
use std::io::Write;
use std::path::Path;

use crate::Trial;
use crate::codec::{self, Effort};
use crate::{fixture, report};

pub(super) fn run(out: &mut impl Write) -> Trial {
    let (baseline, _) = codec::run("baseline", fixture::tiny()?, Effort::Nine)?;
    if baseline.original != baseline.recovered {
        return Err("baseline failed before the retention controls".into());
    }
    let unsupported = fixture::extended()?;
    let directory = codec::stage("unsupported", &unsupported)?;
    let result = codec::encode(&directory, Effort::Nine)?;
    if !expected_refusal(result.status.code(), &result.stderr)
        || directory.join("trial.jxl").try_exists()?
    {
        return Err(format!("unexpected extended JPEG result: {result:?}").into());
    }
    verify_original(&directory, &unsupported)?;

    let interrupted = fixture::thumbnail()?;
    let directory = codec::stage("interrupted", &interrupted)?;
    codec::require_success("/cjxl", &codec::encode(&directory, Effort::Nine)?)?;
    // Cancel after encoding but before the first reconstruction.
    let candidate = directory.join("trial.jxl");
    let size = fs::metadata(&candidate)?.len();
    if size == 0 || size >= u64::try_from(interrupted.len())? {
        return Err("expected a smaller candidate before cancellation".into());
    }
    fs::remove_file(candidate)?;
    verify_original(&directory, &interrupted)?;

    let totals = report::retained(&unsupported, &interrupted)?;
    if totals.collection.saved().0 != 0 {
        return Err("unexpected saving on incomplete verification".into());
    }
    report::write(out, &totals)
}

fn expected_refusal(code: Option<i32>, diagnostic: &[u8]) -> bool {
    code == Some(1) && diagnostic.ends_with(b"EncodeImageJXL() failed.\n")
}

pub(super) fn verify_original(directory: &Path, original: &[u8]) -> Trial {
    let input = directory.join("input.jpg");
    if !input.metadata()?.permissions().readonly() || fs::read(&input)? != original {
        return Err("read-only original changed during retention check".into());
    }
    fs::remove_file(input)?;
    Ok(fs::remove_dir(directory)?)
}

#[cfg(test)]
mod tests {
    #[test]
    fn distinguishes_a_codec_refusal_from_a_tool_failure() {
        let diagnostic = b"EncodeImageJXL() failed.\n";
        assert!(super::expected_refusal(Some(1), diagnostic));
        for code in [None, Some(0), Some(2), Some(137)] {
            assert!(!super::expected_refusal(code, diagnostic));
        }
        assert!(!super::expected_refusal(Some(1), b"cannot open file"));
    }
}
