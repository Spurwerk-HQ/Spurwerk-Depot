// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Exact deployment settings for a cgroup v2 test instance.

use std::ffi::OsString;

use spwk_depot_preview_policy::api::{Bytes, CpuQuota, Processes};

use crate::ProbeResult;

const USAGE: &str = "usage: spwk-depot-preview-probe CPU_BUDGET_US CPU_PERIOD_US MEMORY_BYTES PIDS";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Caps {
    pub(super) cpu: CpuQuota,
    pub(super) memory: Bytes,
    pub(super) processes: Processes,
}

impl Caps {
    pub(super) fn from_arguments(mut args: impl Iterator<Item = OsString>) -> ProbeResult<Self> {
        let mut next = || {
            let argument = args.next().ok_or(USAGE)?;
            positive(argument.to_str().ok_or(USAGE)?, USAGE)
        };
        let caps = Self {
            cpu: CpuQuota {
                budget_micros: next()?,
                period_micros: next()?,
            },
            memory: Bytes(next()?),
            processes: Processes(next()?),
        };
        if args.next().is_some() {
            return Err(USAGE.into());
        }
        Ok(caps)
    }

    pub(super) fn parse(cpu: &str, memory: &str, processes: &str) -> ProbeResult<Self> {
        let mut fields = cpu.split_ascii_whitespace();
        let (Some(budget), Some(period), None) = (fields.next(), fields.next(), fields.next())
        else {
            return Err("invalid cpu.max fields".into());
        };
        Ok(Self {
            cpu: CpuQuota {
                budget_micros: positive(budget, "cpu.max")?,
                period_micros: positive(period, "cpu.max")?,
            },
            memory: Bytes(positive(memory.trim_ascii(), "memory.max")?),
            processes: Processes(positive(processes.trim_ascii(), "pids.max")?),
        })
    }
}

fn positive(value: &str, source: &str) -> ProbeResult<u64> {
    match decimal(value) {
        Some(number) if number > 0 => Ok(number),
        _ => Err(format!("{source} requires a finite positive value").into()),
    }
}

pub(super) fn decimal(value: &str) -> Option<u64> {
    if value.bytes().all(|byte| byte.is_ascii_digit()) {
        value.parse().ok()
    } else {
        None
    }
}
