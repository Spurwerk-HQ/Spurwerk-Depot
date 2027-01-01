// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Two failed import paths for fixed read-only originals.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::Output;

use crate::Trial;
use crate::codec::{self, Effort, Tool};
use crate::{fixture, report};

pub(super) fn run(out: &mut impl Write) -> Trial {
    let (baseline, _) = codec::run("baseline", fixture::tiny()?, Effort::Nine)?;
    if baseline.original != baseline.recovered {
        return Err("baseline failed before the retention controls".into());
    }
    let unsupported = fixture::extended()?;
    let directory = codec::stage("unsupported", &unsupported)?;
    let result = codec::encode(&directory, Effort::Nine)?;
    require_refusal(&result)?;
    if directory.join("trial.jxl").try_exists()? {
        return Err("unexpected candidate after extended JPEG refusal".into());
    }
    verify_original(&directory, &unsupported)?;

    let interrupted = fixture::thumbnail()?;
    let directory = codec::stage("interrupted", &interrupted)?;
    Tool::Encoder.require_success(codec::encode(&directory, Effort::Nine)?.status)?;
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

fn require_refusal(result: &Output) -> Trial {
    if !expected_refusal(result.status.code(), &result.stderr) {
        return Err(format!("unexpected extended JPEG result: {}", result.status).into());
    }
    Ok(())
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
    use std::process::{ExitStatus, Output};

    fn failure() -> Output {
        #[cfg(unix)]
        let status = {
            use std::os::unix::process::ExitStatusExt;
            // Unix wait status stores a normal exit code in the high byte.
            ExitStatus::from_raw(1 << 8)
        };
        #[cfg(windows)]
        let status = {
            use std::os::windows::process::ExitStatusExt;
            ExitStatus::from_raw(1)
        };
        Output {
            status,
            stdout: b"frame-marker".to_vec(),
            stderr: b"/private/fixture.jpg\r\n\xffdiagnostic-marker".to_vec(),
        }
    }

    fn assert_message(error: &dyn std::error::Error, expected: &str) {
        assert_eq!(error.to_string(), expected);
        assert_eq!(format!("{error:?}"), format!("{expected:?}"));
    }

    #[test]
    fn codec_errors_keep_only_the_step_and_status() {
        let output = failure();
        for (tool, name) in [
            (super::Tool::Encoder, "/cjxl"),
            (super::Tool::Decoder, "/djxl"),
        ] {
            let error = tool.require_success(output.status).unwrap_err();
            let expected = format!("{name} exited with {}", output.status);
            assert_message(&*error, &expected);
        }
    }

    #[test]
    fn unexpected_refusal_keeps_both_streams_private() {
        let output = failure();
        let error = super::require_refusal(&output).unwrap_err();
        let expected = format!("unexpected extended JPEG result: {}", output.status);
        assert_message(&*error, &expected);
    }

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
