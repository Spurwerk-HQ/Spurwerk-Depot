// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Synthetic worker observations for OPS-03 and MED-03.

use spwk_depot_preview_policy::api::{
    Bytes, Check, Control, CpuQuota, Enforcement, Isolation, JobSlot, Limit, PreviewRefusal,
    Processes, UploadLimits, Worker, WorkerSlot,
};

const REQUESTED_CPU: CpuQuota = CpuQuota {
    budget_micros: 50_000,
    period_micros: 100_000,
};

fn enforced<T: Copy>(value: T) -> Limit<T> {
    Limit {
        configured: value,
        observed: Enforcement::Enforced(value),
    }
}

fn isolated_worker() -> Worker {
    Worker {
        cpu: enforced(REQUESTED_CPU),
        memory: enforced(Bytes(32_768)),
        processes: enforced(Processes(4)),
        scratch: enforced(Bytes(8_192)),
        isolation: Isolation {
            unprivileged: Check::Verified,
            read_only_root: Check::Verified,
            confinement: Check::Verified,
            restricted_mounts: Check::Verified,
            minimal_image: Check::Verified,
            network_isolation: Check::Verified,
            data_isolation: Check::Verified,
            job_staging: Check::Verified,
        },
    }
}

#[test]
fn accepts_verified_equal_or_tighter_caps_only_for_an_exclusive_slot() {
    let mut worker = isolated_worker();
    assert_eq!(worker.check_start(JobSlot::Exclusive), Ok(()));
    worker.cpu.observed = Enforcement::Enforced(CpuQuota {
        budget_micros: 60_000,
        period_micros: 150_000,
    });
    worker.memory.observed = Enforcement::Enforced(Bytes(16_384));
    worker.processes.observed = Enforcement::Enforced(Processes(2));
    worker.scratch.observed = Enforcement::Enforced(Bytes(4_096));
    assert_eq!(worker.check_start(JobSlot::Exclusive), Ok(()));
    assert_eq!(worker.check_start(JobSlot::Busy), Err(PreviewRefusal::Busy));
    assert_eq!(
        worker.check_start(JobSlot::Unverified),
        Err(PreviewRefusal::Unverified(Control::SingleJob))
    );
    assert_eq!(
        worker.check_start(JobSlot::Shared),
        Err(PreviewRefusal::Missing(Control::SingleJob))
    );
}

#[test]
fn deployment_changes_disable_previews_without_blocking_attachments() {
    let mut worker = isolated_worker();
    assert_eq!(worker.check_start(JobSlot::Exclusive), Ok(()));
    worker.cpu.observed = Enforcement::Missing;
    assert_eq!(
        worker.check_start(JobSlot::Exclusive),
        Err(PreviewRefusal::Missing(Control::Cpu))
    );
    worker.cpu.observed = Enforcement::Unverified;
    assert_eq!(
        worker.check_start(JobSlot::Exclusive),
        Err(PreviewRefusal::Unverified(Control::Cpu))
    );
    worker.cpu = enforced(REQUESTED_CPU);
    worker.memory.observed = Enforcement::Missing;
    assert_eq!(
        worker.check_start(JobSlot::Exclusive),
        Err(PreviewRefusal::Missing(Control::Memory))
    );
    worker.memory.observed = Enforcement::Unverified;
    assert_eq!(
        worker.check_start(JobSlot::Exclusive),
        Err(PreviewRefusal::Unverified(Control::Memory))
    );
    assert_eq!(UploadLimits::default().check_document(Bytes(100)), Ok(()));
}

#[test]
fn compares_cpu_time_per_period_exactly_even_for_large_counters() {
    let mut worker = isolated_worker();
    worker.cpu.configured = CpuQuota {
        budget_micros: u64::MAX - 1,
        period_micros: u64::MAX,
    };
    worker.cpu.observed = Enforcement::Enforced(CpuQuota {
        budget_micros: u64::MAX,
        period_micros: u64::MAX,
    });
    assert_eq!(
        worker.check_start(JobSlot::Exclusive),
        Err(PreviewRefusal::TooPermissive(Control::Cpu))
    );
    worker.cpu.configured.period_micros = 0;
    assert_eq!(
        worker.check_start(JobSlot::Exclusive),
        Err(PreviewRefusal::Misconfigured(Control::Cpu))
    );
}

#[test]
fn rejects_empty_or_overly_permissive_resource_caps() {
    let mut worker = isolated_worker();
    worker.memory.configured = Bytes(0);
    assert_eq!(
        worker.check_start(JobSlot::Exclusive),
        Err(PreviewRefusal::Misconfigured(Control::Memory))
    );
    worker.memory.configured = Bytes(16_384);
    assert_eq!(
        worker.check_start(JobSlot::Exclusive),
        Err(PreviewRefusal::TooPermissive(Control::Memory))
    );
    worker.memory = enforced(Bytes(16_384));
    worker.processes.observed = Enforcement::Enforced(Processes(0));
    assert_eq!(
        worker.check_start(JobSlot::Exclusive),
        Err(PreviewRefusal::Misconfigured(Control::Processes))
    );
    worker.processes.observed = Enforcement::Enforced(Processes(5));
    assert_eq!(
        worker.check_start(JobSlot::Exclusive),
        Err(PreviewRefusal::TooPermissive(Control::Processes))
    );
    worker.processes = enforced(Processes(4));
    worker.scratch.observed = Enforcement::Unverified;
    assert_eq!(
        worker.check_start(JobSlot::Exclusive),
        Err(PreviewRefusal::Unverified(Control::Scratch))
    );
    worker.scratch.observed = Enforcement::Enforced(Bytes(8_193));
    assert_eq!(
        worker.check_start(JobSlot::Exclusive),
        Err(PreviewRefusal::TooPermissive(Control::Scratch))
    );
}

#[test]
fn every_isolation_control_requires_positive_evidence() {
    type Select = fn(&mut Isolation) -> &mut Check;
    let mut worker = isolated_worker();
    let controls: &[(Select, Control)] = &[
        (|state| &mut state.unprivileged, Control::Unprivileged),
        (|state| &mut state.read_only_root, Control::ReadOnlyRoot),
        (|state| &mut state.confinement, Control::Confinement),
        (
            |state| &mut state.restricted_mounts,
            Control::RestrictedMounts,
        ),
        (|state| &mut state.minimal_image, Control::MinimalImage),
        (
            |state| &mut state.network_isolation,
            Control::NetworkIsolation,
        ),
        (|state| &mut state.data_isolation, Control::DataIsolation),
        (|state| &mut state.job_staging, Control::JobStaging),
    ];
    for &(select, control) in controls {
        *select(&mut worker.isolation) = Check::Missing;
        assert_eq!(
            worker.check_start(JobSlot::Exclusive),
            Err(PreviewRefusal::Missing(control))
        );
        *select(&mut worker.isolation) = Check::Unverified;
        assert_eq!(
            worker.check_start(JobSlot::Exclusive),
            Err(PreviewRefusal::Unverified(control))
        );
        *select(&mut worker.isolation) = Check::Verified;
    }
}

#[test]
fn an_interrupted_job_holds_its_worker_until_the_reservation_is_dropped() {
    let slot = WorkerSlot::default();
    let worker = isolated_worker();
    let running = slot.reserve(&worker).expect("idle worker");
    assert_eq!(slot.reserve(&worker).unwrap_err(), PreviewRefusal::Busy);

    drop(running);
    let next = slot.reserve(&worker).expect("interrupted job has stopped");
    drop(next);
}

#[test]
fn a_refused_recheck_invalidates_the_job_until_it_stops() {
    let slot = WorkerSlot::default();
    let worker = isolated_worker();
    let mut no_cpu = worker;
    no_cpu.cpu.observed = Enforcement::Missing;
    let mut no_memory = worker;
    no_memory.memory.observed = Enforcement::Missing;
    let mut incomplete = worker;
    incomplete.isolation.job_staging = Check::Unverified;

    for (changed, refusal) in [
        (no_cpu, PreviewRefusal::Missing(Control::Cpu)),
        (no_memory, PreviewRefusal::Missing(Control::Memory)),
        (incomplete, PreviewRefusal::Unverified(Control::JobStaging)),
    ] {
        let mut running = slot.reserve(&worker).expect("verified worker");
        assert_eq!(running.revalidate(&changed), Err(refusal));
        assert_eq!(slot.reserve(&worker).unwrap_err(), PreviewRefusal::Busy);
        assert_eq!(running.revalidate(&worker), Err(refusal));
        assert_eq!(running.finish(&worker), Err(refusal));
        assert_eq!(slot.reserve(&changed).unwrap_err(), refusal);
    }

    let next = slot.reserve(&worker).expect("fresh protected job");
    assert_eq!(next.finish(&worker), Ok(()));
}

#[test]
fn operator_alerts_distinguish_cpu_and_memory_loss_from_contention() {
    let slot = WorkerSlot::default();
    let worker = isolated_worker();
    let mut changed = worker;
    changed.cpu.observed = Enforcement::Missing;
    let refused = slot.reserve(&changed).unwrap_err();
    assert_eq!(refused.operator_alert(), Some(Control::Cpu));

    let running = slot
        .reserve(&worker)
        .expect("refused start released the slot");
    let busy = slot.reserve(&worker).unwrap_err();
    assert_eq!(busy.operator_alert(), None);

    changed = worker;
    changed.memory.observed = Enforcement::Unverified;
    let failure = running.finish(&changed).unwrap_err();
    assert_eq!(failure, PreviewRefusal::Unverified(Control::Memory));
    assert_eq!(failure.operator_alert(), Some(Control::Memory));
}

#[test]
fn a_second_worker_can_run_while_the_first_keeps_its_slot() {
    let first = WorkerSlot::default();
    let second = WorkerSlot::default();
    let worker = isolated_worker();
    let mut running = first.reserve(&worker).expect("first worker");
    let other = second.reserve(&worker).expect("independent worker");

    let mut tighter = worker;
    tighter.memory.observed = Enforcement::Enforced(Bytes(16_384));
    assert_eq!(running.revalidate(&tighter), Ok(()));
    assert_eq!(other.finish(&worker), Ok(()));
    assert_eq!(first.reserve(&worker).unwrap_err(), PreviewRefusal::Busy);
    assert_eq!(running.finish(&tighter), Ok(()));

    let next = first
        .reserve(&tighter)
        .expect("completed job freed its slot");
    drop(next);
}
