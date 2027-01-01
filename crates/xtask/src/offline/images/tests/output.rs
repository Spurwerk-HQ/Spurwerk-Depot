// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Output, host deadline and exit requirements for both installed probes.

use std::io::Write as _;
use std::time::Duration;

use crate::offline::deadline::Outcome;
use crate::offline::images::{Case, run};

const CPU: &str = "cpu.max=10000 100000 memory.max=67108864 pids.max=16\n\
    nr_throttled_delta=3 throttled_usec_delta=258634\n\
    memory.current_before=32768 memory.current_after=65536\n\
    previews disabled: unverified preview control Memory\n";

const EXHAUSTED: &str = "incomplete CPU evidence after 8 windows: nr_throttled_delta=0 \
    throttled_usec_delta=0 usage_usec_delta=2000000 nr_periods_delta=20\n";

#[must_use]
fn cpu_error(output: &str, outcome: Outcome) -> String {
    run::check_output(Case::Cpu, |mut pipe, _| {
        pipe.write_all(output.as_bytes())?;
        Ok(outcome)
    })
    .unwrap_err()
    .to_string()
}

#[test]
fn failed_cpu_probe_preserves_only_the_bounded_counter_diagnostic() {
    for line in [
        EXHAUSTED.to_owned(),
        EXHAUSTED.replace("nr_throttled_delta=0", "nr_throttled_delta=1"),
        EXHAUSTED.replace(
            "throttled_usec_delta=0",
            "throttled_usec_delta=18446744073709551615",
        ),
    ] {
        let error = cpu_error(&line, Outcome::Failed);
        assert!(error.contains(line.trim_end()), "{error}");
        assert!(run::verify(Case::Cpu, line.as_bytes()).is_err());
    }
    for outcome in [Outcome::Complete, Outcome::Stalled, Outcome::Late] {
        assert!(!cpu_error(EXHAUSTED, outcome).contains("usage_usec_delta"));
    }
}

#[test]
fn malformed_cpu_diagnostics_are_never_echoed() {
    for invalid in [
        EXHAUSTED.repeat(2),
        format!("{EXHAUSTED}private"),
        EXHAUSTED.trim_end().to_owned(),
        EXHAUSTED.replace("8 windows", "9 windows"),
        EXHAUSTED.replace("=0 ", "=1 "),
        EXHAUSTED.replace("=0 ", "=+0 "),
        EXHAUSTED.replace("2000000", "02000000"),
        EXHAUSTED.replace("2000000", "18446744073709551616"),
        EXHAUSTED.replace("2000000", "private"),
        EXHAUSTED.replace("nr_periods_delta", "usage_usec_delta"),
    ] {
        let error = cpu_error(&invalid, Outcome::Failed);
        assert!(!error.contains("private") && !error.contains("usage_usec_delta"));
    }
}

const OUTPUTS: [(Case, &str); 3] = [
    (Case::Gallery, run::PAGE),
    (Case::Cpu, CPU),
    (Case::Limits, run::REPORT),
];

#[test]
fn gallery_requires_the_complete_filtered_document() {
    let page = run::PAGE;
    assert!(run::verify(Case::Gallery, page.as_bytes()).is_ok());
    for invalid in [
        "H0-001".to_owned(),
        page.replace("H0-001", "H0-002"),
        page.replace("H0-001", "H0-001 H0-003"),
        page.replace("de-DE", "en-GB"),
        page.replace("</html>", ""),
        page.repeat(2),
    ] {
        assert!(run::verify(Case::Gallery, invalid.as_bytes()).is_err());
    }
}

#[test]
fn trial_output_stops_at_the_first_excess_byte() {
    for (case, expected) in [(Case::Gallery, run::PAGE), (Case::Limits, run::REPORT)] {
        let doubled = expected.repeat(2);
        let mut bytes = doubled.as_bytes();
        assert!(run::verify(case, &mut bytes).is_err());
        assert_eq!(bytes.len(), expected.len() - 1);
    }
}

#[test]
fn rejects_modified_worker_reports() {
    let report = run::REPORT;
    assert!(run::verify(Case::Limits, report.as_bytes()).is_ok());
    for changed in [
        format!("{report}\n"),
        report.replace("disabled", "accepted"),
        report.replace("root=ro ", ""),
        report.repeat(2),
    ] {
        assert!(run::verify(Case::Limits, changed.as_bytes()).is_err());
    }
}

#[test]
fn installed_probes_require_timely_exit_even_with_matching_output() {
    for (case, expected) in OUTPUTS {
        for outcome in [
            Outcome::Complete,
            Outcome::Late,
            Outcome::Stalled,
            Outcome::Failed,
            Outcome::Running,
        ] {
            let result = run::check_output(case, |mut pipe, budget| {
                assert_eq!(budget, Duration::from_secs(120));
                pipe.write_all(expected.as_bytes())?;
                Ok(outcome)
            });
            assert_eq!(
                result.is_ok(),
                outcome == Outcome::Complete,
                "{case:?} {outcome:?}"
            );
        }
    }
}

#[test]
fn each_measurement_includes_the_attached_command() {
    use std::time::Instant;

    for (case, expected) in OUTPUTS {
        let before = Instant::now();
        let mut inside = Duration::ZERO;
        let elapsed = run::check_output(case, |mut pipe, _| {
            let entered = Instant::now();
            pipe.write_all(expected.as_bytes())?;
            inside = entered.elapsed();
            Ok(Outcome::Complete)
        })
        .expect("verified output");
        assert!(elapsed >= inside && elapsed <= before.elapsed(), "{case:?}");
    }
}

#[test]
fn a_timely_installation_still_requires_exact_output() {
    for (case, expected) in OUTPUTS {
        let extra = run::check_output(case, |mut pipe, _| {
            pipe.write_all(expected.as_bytes())?;
            pipe.write_all(b"!")?;
            Ok(Outcome::Complete)
        });
        assert!(extra.is_err());
        assert!(run::check_output(case, |_, _| Ok(Outcome::Complete)).is_err());

        let failure = run::check_output(case, |_, _| Err("synthetic start failure".into()));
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
    for (case, _) in OUTPUTS {
        let (profile, _) = run::launch(case);
        let expected = profile.completion();
        assert!(expected.verify("exited:0:false").is_ok());
        assert_eq!(
            expected.verify("exited:0:true").is_ok(),
            matches!(case, Case::Limits)
        );
        for report in [
            "",
            "created:0:false",
            "running:0:false",
            "exited:1:false",
            "exited:137:false",
            "exited:137:true",
            "exited:0:",
            "exited:0:false\nexited:0:false",
        ] {
            assert!(expected.verify(report).is_err(), "{case:?} {report}");
        }
    }
}

#[test]
fn cpu_only_requires_complete_evidence_and_a_refusal() {
    run::verify(Case::Cpu, CPU.as_bytes()).unwrap();
    let largest = CPU
        .replace("delta=3 ", "delta=18446744073709551615 ")
        .replace("delta=258634", "delta=18446744073709551615")
        .replace("before=32768", "before=67108863")
        .replace("after=65536", "after=67108863");
    run::verify(Case::Cpu, largest.as_bytes()).unwrap();
    assert!(run::verify(Case::Cpu, &[0xff][..]).is_err());
    for invalid in [
        CPU.replace("cpu.max=10000", "cpu.max=20000"),
        CPU.replace("memory.max=67108864", "memory.max=67108865"),
        CPU.replace("pids.max=16", "pids.max=160"),
        CPU.replace("delta=3 ", "delta=0 "),
        CPU.replace("delta=258634", "delta=0"),
        CPU.replace("before=32768", "before=67108864"),
        CPU.replace("after=65536", "after=67108864"),
        CPU.replace("after=65536", "after=+1"),
        CPU.replace("delta=3 ", "delta=03 "),
        CPU.replace("delta=3 ", "delta=18446744073709551616 "),
        CPU.replace("disabled", "enabled"),
        CPU.replace(" Memory", " CPU"),
        CPU.replace('\n', "\r\n"),
        CPU.trim_end().to_owned(),
        CPU.repeat(2),
        run::REPORT.to_owned(),
    ] {
        assert!(run::verify(Case::Cpu, invalid.as_bytes()).is_err());
    }
    for line in CPU.split_inclusive('\n') {
        for changed in [CPU.replace(line, ""), CPU.replace(line, &line.repeat(2))] {
            assert!(run::verify(Case::Cpu, changed.as_bytes()).is_err());
        }
    }
}

#[test]
fn cpu_only_bounds_the_report_even_without_a_line_break() {
    let mut source = std::io::Read::take(std::io::repeat(b'x'), 512);
    assert!(run::verify(Case::Cpu, &mut source).is_err());
    assert_eq!(source.limit(), 512 - 257);
}
