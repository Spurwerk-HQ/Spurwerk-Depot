// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Synthetic cgroup v2 observations with no host access.

use std::ffi::OsString;

use spwk_depot_preview_policy::api::Bytes;

use crate::ProbeResult;
use crate::caps::Caps;
use crate::memory::{self, Events};
use crate::probe;
use crate::sample::Sample;

const EXPECTED: Caps = probe::TRIAL;

#[test]
fn accepts_positive_decimal_caps_from_the_cli_and_kernel() {
    let args = ["10000", "100000", "67108864", "16"].map(OsString::from);
    assert_eq!(Caps::from_arguments(args.into_iter()).unwrap(), EXPECTED);
    let caps = Caps::parse("10000 100000\n", "67108864\n", "16\n").unwrap();
    assert_eq!(caps, EXPECTED);
}

#[test]
fn rejects_partial_extra_or_invalid_arguments() {
    for args in [
        "10000 100000 67108864",
        "10000 100000 67108864 16 extra",
        "10000 0 67108864 16",
        "10000 100000 max 16",
    ] {
        assert!(Caps::from_arguments(args.split_whitespace().map(OsString::from)).is_err());
    }
}

#[test]
fn rejects_unlimited_zero_malformed_and_overflowing_controls() {
    for cpu in ["max 100000", "0 100000", "1 0", "1", "1 2 3", "-1 100000"] {
        assert!(Caps::parse(cpu, "1", "1").is_err(), "{cpu}");
    }
    for value in ["max", "", "0", "1 2", "+1", "18446744073709551616"] {
        assert!(Caps::parse("1 2", value, "1").is_err(), "{value}");
        assert!(Caps::parse("1 2", "1", value).is_err(), "{value}");
    }
}

const CPU_BEFORE: &str = "nr_throttled 3\nthrottled_usec 500\n";

fn fixed_accounting(counters: &str) -> String {
    format!("usage_usec 100\nnr_periods 4\n{counters}")
}

fn throttling(counters: &str) -> ProbeResult<Sample> {
    with_override("/sys/fs/cgroup/cpu.stat", &fixed_accounting(counters))
}

fn fixture(name: &str) -> ProbeResult<String> {
    let value = match name {
        "/proc/self/cgroup" => "0::/\n",
        "/sys/fs/cgroup/cpu.max" => "10000 100000\n",
        "/sys/fs/cgroup/memory.max" => "67108864\n",
        "/sys/fs/cgroup/pids.max" => "16\n",
        "/sys/fs/cgroup/pids.current" => "1\n",
        "/sys/fs/cgroup/memory.current" => "32768\n",
        "/sys/fs/cgroup/cpu.stat" => return Ok(fixed_accounting(CPU_BEFORE)),
        _ => return Err("unrecognised kernel file".into()),
    };
    Ok(value.to_owned())
}

fn with_override(name: &str, value: &str) -> ProbeResult<Sample> {
    Sample::capture(EXPECTED, |file| {
        if file == name {
            Ok(value.to_owned())
        } else {
            fixture(file)
        }
    })
}

#[test]
fn distinguishes_an_unlimited_process_count_from_an_inherited_limit() {
    for (value, message) in [
        ("max", "pids.max requires a finite positive value"),
        ("32", "pids.max expected 16, observed 32"),
    ] {
        let error = with_override("/sys/fs/cgroup/pids.max", value).unwrap_err();
        assert_eq!(error.to_string(), message);
    }
}

#[test]
fn rejects_missing_mismatched_and_shared_evidence() {
    for (name, value) in [
        ("/proc/self/cgroup", "0::/other"),
        ("/sys/fs/cgroup/cpu.max", "20000 100000"),
        ("/sys/fs/cgroup/memory.max", "33554432"),
        ("/sys/fs/cgroup/pids.max", "32"),
        ("/sys/fs/cgroup/pids.current", "2"),
        ("/sys/fs/cgroup/memory.current", "67108865"),
    ] {
        assert!(with_override(name, value).is_err(), "{name}");
        let result = Sample::capture(EXPECTED, |file| {
            if file == name {
                Err("missing file".into())
            } else {
                fixture(file)
            }
        });
        assert!(result.is_err(), "{name}");
    }
}

#[test]
fn requires_distinct_complete_cpu_counters() {
    for value in [
        "",
        "nr_throttled 1",
        "nr_throttled 0\nthrottled_usec invalid",
        "nr_throttled 0 1\nthrottled_usec 2",
        "nr_throttled 0\nnr_throttled 1\nthrottled_usec 1",
    ] {
        assert!(throttling(value).is_err());
    }
}

#[test]
fn reports_only_new_throttling_and_rejects_stale_or_reset_counters() {
    let before = Sample::capture(EXPECTED, fixture).unwrap();
    let after = |stats| throttling(stats).unwrap();
    for counters in [
        CPU_BEFORE,
        "nr_throttled 4\nthrottled_usec 500",
        "nr_throttled 1\nthrottled_usec 900",
        "nr_throttled 4\nthrottled_usec 1",
    ] {
        assert!(after(counters).since(before).is_err(), "{counters}");
    }
    let sample = after("nr_throttled 5\nthrottled_usec 701");
    assert_eq!(sample.memory, Bytes(32_768));
    let delta = sample.since(before).unwrap();
    assert_eq!(delta.periods, 2);
    assert_eq!(delta.duration.as_micros(), 201);
}

#[test]
fn accepts_delayed_throttling_only_after_both_counters_advance() {
    let before = Sample::capture(EXPECTED, fixture).unwrap();
    let mut samples = [
        CPU_BEFORE,
        "nr_throttled 4\nthrottled_usec 500",
        "nr_throttled 4\nthrottled_usec 712",
    ]
    .into_iter();
    let after = probe::observe(before, || throttling(samples.next().unwrap())).unwrap();
    let change = after.since(before).unwrap();
    assert_eq!(change.periods, 1);
    assert_eq!(change.duration.as_micros(), 212);
    assert_eq!(samples.next(), None);
}

#[test]
fn exhaustion_reports_only_the_observed_deltas_without_admitting_the_worker() {
    let before = Sample::capture(EXPECTED, fixture).unwrap();
    for (stats, periods, micros) in [
        (CPU_BEFORE, 0, 0),
        ("nr_throttled 5\nthrottled_usec 500", 2, 0),
        ("nr_throttled 3\nthrottled_usec 819", 0, 319),
    ] {
        let last = throttling(stats).unwrap();
        let error = probe::observe(before, || Ok(last)).unwrap_err();
        assert_eq!(
            error.to_string(),
            format!(
                "incomplete CPU evidence after 8 windows: nr_throttled_delta={periods} \
                 throttled_usec_delta={micros} usage_usec_delta=0 nr_periods_delta=0"
            )
        );
    }
}

#[test]
fn cpu_usage_and_elapsed_periods_never_replace_throttling() {
    let before = Sample::capture(EXPECTED, fixture).unwrap();
    let busy = with_override(
        "/sys/fs/cgroup/cpu.stat",
        "usage_usec 2000100\nnr_periods 24\nnr_throttled 3\nthrottled_usec 500",
    )
    .unwrap();
    let failure = probe::observe(before, || Ok(busy)).unwrap_err();
    assert_eq!(
        failure.to_string(),
        "incomplete CPU evidence after 8 windows: nr_throttled_delta=0 throttled_usec_delta=0 \
         usage_usec_delta=2000000 nr_periods_delta=20"
    );
}

#[test]
fn cpu_only_reports_exhaustion_but_never_copies_other_errors() {
    let before = Sample::capture(EXPECTED, fixture).unwrap();
    let failure = probe::observe(before, || Ok(before)).unwrap_err();
    let expected = "incomplete CPU evidence after 8 windows: nr_throttled_delta=0 \
        throttled_usec_delta=0 usage_usec_delta=0 nr_periods_delta=0\n";
    assert_eq!(format!("{failure:?}\n"), expected);
    let mut output = Vec::new();
    assert!(probe::finish(&mut output, EXPECTED, Err(failure)).is_err());
    assert_eq!(output, expected.as_bytes());

    output.clear();
    assert!(probe::finish(&mut output, EXPECTED, Err("private".into())).is_err());
    assert_eq!(output, b"");
}

#[test]
fn rejects_partial_or_reset_cpu_accounting() {
    let before = Sample::capture(EXPECTED, fixture).unwrap();
    for counters in [
        "usage_usec 100",
        "nr_periods 4",
        "usage_usec 100\nnr_periods 4\nnr_periods 4",
        "usage_usec 100\nusage_usec 100\nnr_periods 4",
    ] {
        let stats = format!("{counters}\nnr_throttled 4\nthrottled_usec 701");
        assert!(with_override("/sys/fs/cgroup/cpu.stat", &stats).is_err());
    }
    for counters in [
        "usage_usec 99\nnr_periods 5",
        "usage_usec 200\nnr_periods 3",
    ] {
        let stats = format!("{counters}\nnr_throttled 4\nthrottled_usec 701");
        let current = with_override("/sys/fs/cgroup/cpu.stat", &stats).unwrap();
        assert!(current.since(before).is_err());
    }
}

#[test]
fn stale_observations_are_bounded_and_do_not_hide_a_reset() {
    const WINDOWS: usize = 8;
    let before = Sample::capture(EXPECTED, fixture).unwrap();
    let mut calls = 0;
    let result = probe::observe(before, || {
        calls += 1;
        assert!(calls <= WINDOWS);
        Ok(before)
    });
    assert!(result.is_err());
    assert_eq!(calls, WINDOWS);
    let mut samples = [
        "nr_throttled 5\nthrottled_usec 500",
        "nr_throttled 4\nthrottled_usec 701",
    ]
    .into_iter();
    let result = probe::observe(before, || throttling(samples.next().unwrap()));
    assert_eq!(result.unwrap_err().to_string(), "nr_throttled reset");
}

#[test]
fn bounds_kernel_reads_and_rejects_invalid_text() {
    let bytes = vec![b'0'; 4_096];
    assert!(probe::bounded(bytes.as_slice()).is_ok());
    let oversized = vec![b'0'; 4_097];
    assert!(probe::bounded(oversized.as_slice()).is_err());
    assert!(probe::bounded([0xff].as_slice()).is_err());
}

#[test]
fn only_successful_samples_emit_evidence_and_explain_its_limits() {
    let before = Sample::capture(EXPECTED, fixture).unwrap();
    let mut report = Vec::new();
    assert!(probe::report(&mut report, EXPECTED, before, before).is_err());
    assert_eq!(report, b"");
    let stats = "nr_throttled 4\nthrottled_usec 701";
    let after = throttling(stats).unwrap();
    probe::report(&mut report, EXPECTED, before, after).unwrap();
    let output = String::from_utf8(report).unwrap();
    assert!(output.contains("nr_throttled_delta=1 throttled_usec_delta=201"));
    assert!(output.contains("memory.max=67108864"));
    assert!(output.contains("memory.current_before=32768 memory.current_after=32768"));
    assert!(output.contains("previews disabled: unverified preview control Memory"));
}

fn disposable_fixture(file: &str) -> ProbeResult<String> {
    match file {
        "/sys/fs/cgroup/memory.swap.max" | "/sys/fs/cgroup/memory.oom.group" => {
            Ok("0\n".to_owned())
        }
        _ => fixture(file),
    }
}

#[test]
fn memory_trial_requires_the_fixed_private_disposable_container() {
    assert!(memory::verify_trial(memory::PARENT, disposable_fixture).is_ok());
    for (name, value) in [
        ("/proc/self/cgroup", "0::/shared"),
        ("/sys/fs/cgroup/memory.max", "134217728"),
        ("/sys/fs/cgroup/memory.swap.max", "max"),
        ("/sys/fs/cgroup/memory.swap.max", "4096"),
        ("/sys/fs/cgroup/memory.oom.group", "1"),
        ("/sys/fs/cgroup/pids.current", "2"),
    ] {
        let result = memory::verify_trial(memory::PARENT, |file| {
            if file == name {
                Ok(value.to_owned())
            } else {
                disposable_fixture(file)
            }
        });
        assert!(result.is_err(), "{name}");
    }
    assert!(memory::verify_trial(memory::PARENT, fixture).is_err());
}

#[test]
fn only_a_new_local_limit_hit_and_one_killed_child_prove_memory_enforcement() {
    let before = Events::parse("max 14\noom 3\noom_kill 4").unwrap();
    let after = Events::parse("oom_kill 5\nmax 25\noom_group_kill 0\noom 5").unwrap();
    assert!(after.verify_after(before, Some(9)).is_ok());
    for signal in [None, Some(15), Some(137)] {
        assert!(after.verify_after(before, signal).is_err());
    }
    for text in [
        "max 14\noom 5\noom_kill 5",
        "max 20\noom 2\noom_kill 5",
        "max 20\noom 3\noom_kill 5",
        "max 20\noom 5\noom_kill 4",
        "max 20\noom 5\noom_kill 6",
    ] {
        let sample = Events::parse(text).unwrap();
        assert!(sample.verify_after(before, Some(9)).is_err(), "{text}");
    }
}

#[test]
fn missing_duplicated_or_invalid_local_counters_cannot_confirm_a_kill() {
    for text in [
        "max 2\noom 1\noom_group_kill 1",
        "max 2\noom 1\noom_kill 1\noom_kill 1",
        "max 2\noom 1\noom_kill abc",
        "max 2\noom_kill 1",
        "oom 1\noom_kill 1",
    ] {
        assert!(Events::parse(text).is_err(), "{text}");
    }
}

fn task_trial(denial: std::io::Result<()>, counter: &str) -> ProbeResult<()> {
    use std::cell::Cell;

    use crate::tasks;

    let attempts = Cell::new(0_u64);
    let read = |file: &str| match file {
        "/sys/fs/cgroup/pids.current" => Ok((1 + attempts.get().min(15)).to_string()),
        "/sys/fs/cgroup/pids.events" if attempts.get() == 16 => Ok(counter.to_owned()),
        "/sys/fs/cgroup/pids.events" => Ok("max 7\n".to_owned()),
        _ => disposable_fixture(file),
    };
    let mut last_attempt = Some(denial);
    let outcome = tasks::verify(read, || {
        attempts.set(attempts.get() + 1);
        if attempts.get() == 16 {
            return last_attempt.take().unwrap();
        }
        Ok(())
    });
    assert_eq!(attempts.get(), 16);
    outcome
}

#[test]
fn task_limit_requires_one_denied_attempt_and_a_new_max_event() {
    use std::io::ErrorKind;

    let refusal = || Err(ErrorKind::WouldBlock.into());
    assert!(task_trial(refusal(), "max 8").is_ok());
    for text in ["max 7", "max 6", "max 9", "", "max 8\nmax 8"] {
        assert!(task_trial(refusal(), text).is_err(), "{text}");
    }
    assert!(task_trial(Ok(()), "max 8").is_err());
    assert!(task_trial(Err(ErrorKind::PermissionDenied.into()), "max 8").is_err());
}
