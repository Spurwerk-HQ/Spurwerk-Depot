// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Link the measured controls to the worker policy without granting a preview.

use spwk_depot_preview_policy::api::{
    Bytes, Enforcement, Isolation, JobSlot, Limit, PreviewRefusal, Worker,
};

use crate::ProbeResult;
use crate::caps::Caps;

pub(super) const SCRATCH: Bytes = Bytes(1024 * 1024);

/// Records the controls demonstrated for one cgroup.
pub(super) fn after_cpu(caps: Caps, memory: Enforcement<Bytes>) -> Worker {
    Worker {
        cpu: Limit {
            configured: caps.cpu,
            observed: Enforcement::Enforced(caps.cpu),
        },
        memory: Limit {
            configured: caps.memory,
            observed: memory,
        },
        processes: Limit {
            configured: caps.processes,
            observed: Enforcement::Unverified,
        },
        scratch: Limit {
            configured: SCRATCH,
            observed: Enforcement::Unverified,
        },
        isolation: Isolation::default(),
    }
}

pub(super) fn refusal(worker: &Worker) -> ProbeResult<PreviewRefusal> {
    match worker.check_start(JobSlot::Unverified) {
        Err(refusal) => Ok(refusal),
        Ok(()) => Err("incomplete probe evidence authorised a preview".into()),
    }
}

#[cfg(any(test, target_os = "linux"))]
#[derive(Clone, Copy, Debug)]
enum Evidence {
    CpuAndMemory,
    AllLimits(crate::identity::Snapshot),
}

#[cfg(any(test, target_os = "linux"))]
pub(super) fn memory_only(output: impl std::io::Write) -> ProbeResult<()> {
    report(output, Evidence::CpuAndMemory)
}

#[cfg(any(test, target_os = "linux"))]
pub(super) fn limits(
    output: impl std::io::Write,
    mut identity: impl FnMut() -> ProbeResult<crate::identity::Snapshot>,
    mut scratch: impl FnMut() -> ProbeResult<crate::scratch::Contents>,
    mut descriptors: impl FnMut() -> ProbeResult<()>,
    trial: impl FnOnce() -> ProbeResult<()>,
) -> ProbeResult<()> {
    let mut snapshot = || -> ProbeResult<_> {
        let evidence = identity()?;
        if scratch()? != crate::scratch::Contents::Empty {
            return Err("unexpected worker scratch entry".into());
        }
        descriptors()?;
        Ok(evidence)
    };
    snapshot()?;
    trial()?;
    report(output, Evidence::AllLimits(snapshot()?))
}

#[cfg(any(test, target_os = "linux"))]
fn report(mut output: impl std::io::Write, evidence: Evidence) -> ProbeResult<()> {
    use crate::probe::TRIAL;

    let mut worker = after_cpu(TRIAL, Enforcement::Enforced(TRIAL.memory));
    let details = match evidence {
        Evidence::CpuAndMemory => String::new(),
        Evidence::AllLimits(snapshot) => {
            use crate::identity::ACCOUNT;

            worker.isolation = snapshot.isolation();
            worker.processes.observed = Enforcement::Enforced(TRIAL.processes);
            worker.scratch.observed = Enforcement::Enforced(SCRATCH);
            format!(
                "pids.max={} max_delta=1 scratch.bytes={} overflow=ENOSPC \
                 scratch.entries=empty-occupied-empty \
                 uid={ACCOUNT} gid={ACCOUNT} caps=empty no_new_privs=1 \
                 seccomp=filter root=ro links=loopback-only fds=stdio-only ",
                TRIAL.processes.0, SCRATCH.0
            )
        }
    };
    let refusal = refusal(&worker)?;
    writeln!(
        output,
        "memory.max={} child=SIGKILL oom_kill_delta=1 {details}previews disabled: {refusal}",
        TRIAL.memory.0
    )?;
    output.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use spwk_depot_preview_policy::api::{Control, Enforcement, PreviewRefusal};

    use crate::probe::TRIAL;
    use crate::scratch::Contents;

    #[test]
    fn observing_a_process_cap_does_not_demonstrate_enforcement() {
        let mut output = Vec::new();
        super::memory_only(&mut output).unwrap();
        assert_eq!(
            String::from_utf8(output).unwrap(),
            "memory.max=67108864 child=SIGKILL oom_kill_delta=1 \
             previews disabled: unverified preview control Processes\n"
        );
    }

    #[test]
    fn a_missing_memory_limit_disables_previews() {
        let worker = super::after_cpu(TRIAL, Enforcement::Missing);
        let refusal = super::refusal(&worker).unwrap();
        assert_eq!(refusal, PreviewRefusal::Missing(Control::Memory));
    }

    fn require_stop(
        scratch: impl FnMut() -> crate::ProbeResult<Contents>,
        descriptors: impl FnMut() -> crate::ProbeResult<()>,
        expected: &str,
        expected_trials: usize,
    ) {
        let mut output = Vec::new();
        let mut trials = 0;
        let error = super::limits(
            &mut output,
            || Ok(crate::identity::tests::complete()),
            scratch,
            descriptors,
            || {
                trials += 1;
                Ok(())
            },
        )
        .unwrap_err();
        assert_eq!(error.to_string(), expected);
        assert_eq!(trials, expected_trials);
        assert_eq!(output, [0_u8; 0]);
    }

    #[test]
    fn descriptor_failures_stop_the_trial_before_reporting() {
        for failure in [1, 2] {
            let mut checks = 0;
            require_stop(
                || Ok(Contents::Empty),
                || {
                    checks += 1;
                    if checks == failure {
                        return Err("descriptor check failed".into());
                    }
                    Ok(())
                },
                "descriptor check failed",
                failure - 1,
            );
            assert_eq!(checks, failure);
        }
    }

    #[test]
    fn stale_scratch_refuses_the_trial_and_leftovers_withhold_the_report() {
        for failure in [1, 2] {
            let mut checks = 0;
            require_stop(
                || {
                    checks += 1;
                    if checks == failure {
                        return Ok(Contents::Occupied);
                    }
                    Ok(Contents::Empty)
                },
                || Ok(()),
                "unexpected worker scratch entry",
                failure - 1,
            );
            assert_eq!(checks, failure);
        }
    }

    #[test]
    fn a_failed_directory_read_is_not_a_clean_directory() {
        require_stop(
            || Err("scratch read failed".into()),
            || Ok(()),
            "scratch read failed",
            0,
        );
    }

    #[test]
    fn four_confirmed_limits_still_require_isolation_evidence() {
        let mut output = Vec::new();
        super::limits(
            &mut output,
            || Ok(crate::identity::tests::complete()),
            || Ok(Contents::Empty),
            || Ok(()),
            || Ok(()),
        )
        .unwrap();
        assert_eq!(
            String::from_utf8(output).unwrap(),
            include_str!("../limits-trial.txt")
        );
    }
}
