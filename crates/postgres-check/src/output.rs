// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Output checks for the disposable PostgreSQL trial.

use std::process::Output;

use super::Trial;
use super::cluster::Profile;

#[derive(Clone, Copy, Debug)]
pub(super) enum Step {
    RootlessCheck,
    ContainerCreation,
    Initialise,
    ServerControl,
    Query,
    Dump,
    Restore,
}

impl Step {
    /// Returns trimmed output for local comparison only.
    ///
    /// # Errors
    /// Reports the step and failure without retaining either output stream.
    pub(super) fn verified(self, output: &Output) -> Trial<&str> {
        if !output.status.success() {
            return Err(format!("{self:?} failed with {}", output.status).into());
        }
        let Ok(text) = std::str::from_utf8(&output.stdout) else {
            return Err(format!("{self:?} returned invalid UTF-8").into());
        };
        Ok(text.trim())
    }
}

pub(super) fn require_rows(actual: &str, expected: &str) -> Trial {
    if actual != expected {
        return Err("unexpected query result".into());
    }
    Ok(())
}

pub(super) fn require_missing_recipient(output: &Output, profile: Profile) -> Trial {
    let reason = std::str::from_utf8(&output.stderr)?;
    let missing = format!(r#"role "{}" does not exist"#, profile.retired_recipient());
    if output.status.code() != Some(1) || !reason.contains(&missing) {
        return Err("expected the missing grant recipient during restore".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::process::{ExitStatus, Output};

    use super::{Step, require_missing_recipient, require_rows};
    use crate::cluster::Profile;
    use crate::session::Response;
    use crate::with_cleanup;

    const INPUT: &str = "SELECT marker\nconnection=synthetic\rreceipt=marker";

    fn failure() -> Output {
        #[cfg(unix)]
        let status = {
            use std::os::unix::process::ExitStatusExt;
            // A normal Unix wait status stores the exit code in the high byte.
            ExitStatus::from_raw(1 << 8)
        };
        #[cfg(windows)]
        let status = {
            use std::os::windows::process::ExitStatusExt;
            ExitStatus::from_raw(1)
        };
        Output {
            status,
            stdout: INPUT.as_bytes().to_vec(),
            stderr: INPUT.as_bytes().to_vec(),
        }
    }

    fn assert_diagnostic(error: &dyn std::error::Error, expected: &str) {
        assert_eq!(error.to_string(), expected);
        assert_eq!(format!("{error:?}"), format!("{expected:?}"));
    }

    #[test]
    fn command_failure_and_cleanup_do_not_relay_process_output() {
        let output = failure();
        let failed = Step::Restore.verified(&output);
        let error = with_cleanup(failed, Err("cleanup refused".into())).unwrap_err();
        let expected = format!(
            "Restore failed with {}. Cleanup failed: cleanup refused",
            output.status
        );
        assert_diagnostic(error.as_ref(), &expected);
    }

    #[test]
    fn invalid_output_does_not_expose_the_original_bytes() {
        let mut output = failure();
        output.status = ExitStatus::default();
        output.stdout.push(0xff);
        let error = Step::Query.verified(&output).unwrap_err();
        assert_diagnostic(error.as_ref(), "Query returned invalid UTF-8");
    }

    #[test]
    fn comparison_never_prints_the_expected_or_observed_record() {
        require_rows(INPUT, INPUT).unwrap();
        for (actual, expected) in [(INPUT, ""), ("", INPUT)] {
            let error = require_rows(actual, expected).unwrap_err();
            assert_diagnostic(error.as_ref(), "unexpected query result");
        }
    }

    #[test]
    fn missing_recipient_requires_both_the_exit_code_and_the_reason() {
        const EXPECTED: &str = "expected the missing grant recipient during restore";
        let mut output = failure();
        let error = require_missing_recipient(&output, Profile::Provided).unwrap_err();
        assert_diagnostic(error.as_ref(), EXPECTED);
        output
            .stderr
            .extend_from_slice(br#" role "depot_retired" does not exist"#);
        require_missing_recipient(&output, Profile::Provided).unwrap();
        output.status = ExitStatus::default();
        let error = require_missing_recipient(&output, Profile::Provided).unwrap_err();
        assert_diagnostic(error.as_ref(), EXPECTED);
    }

    #[test]
    fn both_recovery_targets_require_their_own_missing_recipient() {
        for (profile, recipient, other) in [
            (Profile::Provided, "depot_retired", Profile::Bundled),
            (Profile::Bundled, "bundled_retired", Profile::Provided),
        ] {
            let mut output = failure();
            output.stderr = format!(r#"role "{recipient}" does not exist"#).into_bytes();
            require_missing_recipient(&output, profile).unwrap();
            let error = require_missing_recipient(&output, other).unwrap_err();
            assert_diagnostic(
                error.as_ref(),
                "expected the missing grant recipient during restore",
            );
        }
    }

    #[test]
    fn unexpected_rows_do_not_reveal_receipt_values() {
        let rows = Response::Rows(INPUT.to_owned());
        assert_eq!(format!("{rows:?}"), "Rows");
    }
}
