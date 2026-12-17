// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Link the measured controls to the worker policy without granting a preview.

use spwk_depot_preview_policy::api::{
    Bytes, Enforcement, Isolation, JobSlot, Limit, PreviewRefusal, Worker,
};

use crate::ProbeResult;
use crate::caps::Caps;

/// Checks the worker after a successful CPU observation in this cgroup.
pub(super) fn after_cpu(caps: Caps, memory: Enforcement<Bytes>) -> ProbeResult<PreviewRefusal> {
    let worker = Worker {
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
            configured: Bytes(0),
            observed: Enforcement::Unverified,
        },
        isolation: Isolation::default(),
    };
    match worker.check_start(JobSlot::Unverified) {
        Err(refusal) => Ok(refusal),
        Ok(()) => Err("incomplete probe evidence authorised a preview".into()),
    }
}

#[cfg(test)]
mod tests {
    use spwk_depot_preview_policy::api::{Control, Enforcement, PreviewRefusal};

    use super::after_cpu;
    use crate::probe::TRIAL;

    #[test]
    fn observing_a_process_cap_does_not_demonstrate_enforcement() {
        let refusal = after_cpu(TRIAL, Enforcement::Enforced(TRIAL.memory)).unwrap();
        assert_eq!(refusal, PreviewRefusal::Unverified(Control::Processes));
    }

    #[test]
    fn a_missing_memory_limit_disables_previews() {
        let refusal = after_cpu(TRIAL, Enforcement::Missing).unwrap();
        assert_eq!(refusal, PreviewRefusal::Missing(Control::Memory));
    }
}
