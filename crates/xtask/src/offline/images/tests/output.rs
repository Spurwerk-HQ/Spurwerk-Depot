// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Output, host deadline and exit requirements for both installed probes.

use std::io::Write as _;
use std::time::Duration;

use crate::offline::deadline::Outcome;
use crate::offline::images::{Role, run};

#[test]
fn gallery_requires_the_complete_filtered_document() {
    let page = run::PAGE;
    assert!(run::verify(Role::Gallery, page.as_bytes()).is_ok());
    for invalid in [
        "H0-001".to_owned(),
        page.replace("H0-001", "H0-002"),
        page.replace("H0-001", "H0-001 H0-003"),
        page.replace("de-DE", "en-GB"),
        page.replace("</html>", ""),
        page.repeat(2),
    ] {
        assert!(run::verify(Role::Gallery, invalid.as_bytes()).is_err());
    }
}

#[test]
fn trial_output_stops_at_the_first_excess_byte() {
    for (role, expected) in [(Role::Gallery, run::PAGE), (Role::Preview, run::REPORT)] {
        let doubled = expected.repeat(2);
        let mut bytes = doubled.as_bytes();
        assert!(run::verify(role, &mut bytes).is_err());
        assert_eq!(bytes.len(), expected.len() - 1);
    }
}

#[test]
fn rejects_modified_worker_reports() {
    let report = run::REPORT;
    assert!(run::verify(Role::Preview, report.as_bytes()).is_ok());
    for changed in [
        format!("{report}\n"),
        report.replace("disabled", "accepted"),
        report.replace("root=ro ", ""),
        report.repeat(2),
    ] {
        assert!(run::verify(Role::Preview, changed.as_bytes()).is_err());
    }
}

#[test]
fn installed_probes_require_timely_exit_even_with_matching_output() {
    for (role, expected) in [(Role::Gallery, run::PAGE), (Role::Preview, run::REPORT)] {
        for outcome in [
            Outcome::Complete,
            Outcome::Late,
            Outcome::Stalled,
            Outcome::Failed,
            Outcome::Running,
        ] {
            let result = run::check_output(role, |mut pipe, budget| {
                assert_eq!(budget, Duration::from_secs(120));
                pipe.write_all(expected.as_bytes())?;
                Ok(outcome)
            });
            assert_eq!(
                result.is_ok(),
                outcome == Outcome::Complete,
                "{role:?} {outcome:?}"
            );
        }
    }
}

#[test]
fn a_timely_installation_still_requires_exact_output() {
    for (role, expected) in [(Role::Gallery, run::PAGE), (Role::Preview, run::REPORT)] {
        let extra = run::check_output(role, |mut pipe, _| {
            pipe.write_all(expected.as_bytes())?;
            pipe.write_all(b"!")?;
            Ok(Outcome::Complete)
        });
        assert!(extra.is_err());
        assert!(run::check_output(role, |_, _| Ok(Outcome::Complete)).is_err());

        let failure = run::check_output(role, |_, _| Err("synthetic start failure".into()));
        assert!(
            failure
                .unwrap_err()
                .to_string()
                .contains("synthetic start failure")
        );
    }
}

#[test]
fn installation_requires_success_from_the_engine_after_attach() {
    for role in [Role::Gallery, Role::Preview] {
        let (profile, _) = run::launch(role);
        let expected = profile.completion();
        assert!(expected.verify("single|exited:0:false").is_ok());
        assert_eq!(
            expected.verify("single|exited:0:true").is_ok(),
            matches!(role, Role::Preview)
        );
        for report in [
            "",
            "single|created:0:false",
            "single|running:0:false",
            "single|exited:1:false",
            "single|exited:137:false",
            "single|exited:137:true",
            "single|exited:0:",
            "single|exited:0:false\nsingle|exited:0:false",
        ] {
            assert!(expected.verify(report).is_err(), "{role:?} {report}");
        }
    }
}
