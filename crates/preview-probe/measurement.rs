// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Kernel cgroup v2 settings and resource counters for the isolated process.

use std::fmt;
use std::io;
use std::num::NonZeroU64;
use std::time::{Duration, Instant};

const JOB_LIMIT: Duration = Duration::from_secs(120);
const CPU_PERIOD_US: u32 = 100_000;

#[derive(Clone, Copy)]
pub(super) struct WorkerLimits {
    pub(super) cpu_quota_us: u32,
    pub(super) memory_mib: u32,
}

impl WorkerLimits {
    fn memory_bytes(self) -> u64 {
        u64::from(self.memory_mib) * 1024 * 1024
    }

    fn verify(self, read: impl Fn(&str) -> io::Result<String>) -> io::Result<()> {
        let cpu = format!("{} {CPU_PERIOD_US}", self.cpu_quota_us);
        let memory = self.memory_bytes().to_string();
        for (path, expected) in [
            ("/proc/self/cgroup", "0::/"),
            ("/sys/fs/cgroup/cpu.max", &cpu),
            ("/sys/fs/cgroup/memory.max", &memory),
            ("/sys/fs/cgroup/memory.swap.max", "0"),
            ("/sys/fs/cgroup/pids.max", "16"),
            ("/sys/fs/cgroup/pids.current", "1"),
        ] {
            if read(path)?.trim_ascii() != expected {
                return Err(io::Error::other(format!(
                    "unexpected isolation setting in {path}"
                )));
            }
        }
        Ok(())
    }

    pub(super) fn start(
        self,
        read: impl Fn(&str) -> io::Result<String>,
    ) -> io::Result<Measurement> {
        self.verify(read)?;
        let start = Instant::now();
        Ok(Measurement {
            limits: self,
            start,
            job: start,
        })
    }
}

/// One fresh cgroup per batch, with a separate deadline for each serial job.
pub(super) struct Measurement {
    limits: WorkerLimits,
    start: Instant,
    job: Instant,
}

impl Measurement {
    pub(super) fn checkpoint(
        &mut self,
        read: impl Fn(&str) -> io::Result<String>,
    ) -> io::Result<()> {
        self.limits.verify(read)?;
        let now = Instant::now();
        check_time(now.duration_since(self.job))?;
        self.job = now;
        Ok(())
    }

    pub(super) fn finish(
        mut self,
        read: impl Fn(&str) -> io::Result<String>,
    ) -> io::Result<Report> {
        let cpu = usage(&read("/sys/fs/cgroup/cpu.stat")?)?;
        let peak = positive(read("/sys/fs/cgroup/memory.peak")?.trim_ascii())?;
        if peak.get() > self.limits.memory_bytes() {
            return Err(io::Error::other("memory peak exceeds trial budget"));
        }
        self.checkpoint(read)?;
        let elapsed_us = self.job.duration_since(self.start).as_micros();
        if elapsed_us == 0 {
            return Err(io::Error::other("no measurable elapsed time"));
        }
        Ok(Report {
            elapsed_us,
            cpu,
            peak,
        })
    }
}

pub(super) struct Report {
    elapsed_us: u128,
    cpu: NonZeroU64,
    peak: NonZeroU64,
}

impl fmt::Display for Report {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            out,
            "elapsed_us={} cpu_us={} peak_bytes={}",
            self.elapsed_us, self.cpu, self.peak
        )
    }
}

fn check_time(elapsed: Duration) -> io::Result<()> {
    if elapsed >= JOB_LIMIT {
        return Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "preview job exceeded the time limit",
        ));
    }
    Ok(())
}

fn usage(stats: &str) -> io::Result<NonZeroU64> {
    let mut counters = stats.lines().filter_map(|line| {
        let mut fields = line.split_ascii_whitespace();
        (fields.next() == Some("usage_usec")).then_some(fields)
    });
    let (Some(mut fields), None) = (counters.next(), counters.next()) else {
        return Err(io::Error::other("expected exactly one CPU usage counter"));
    };
    let (Some(value), None) = (fields.next(), fields.next()) else {
        return Err(io::Error::other("invalid CPU usage counter"));
    };
    positive(value)
}

fn positive(value: &str) -> io::Result<NonZeroU64> {
    if !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(io::Error::other("expected a decimal counter"));
    }
    value.parse().map_err(io::Error::other)
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::time::Duration;

    use super::{JOB_LIMIT, WorkerLimits, check_time, usage};

    const HEIF: WorkerLimits = WorkerLimits {
        cpu_quota_us: 100_000,
        memory_mib: 512,
    };

    #[test]
    fn refuses_each_missing_or_weakened_setting() {
        let entries = [
            ("/proc/self/cgroup", "0::/"),
            ("/sys/fs/cgroup/cpu.max", "100000 100000"),
            ("/sys/fs/cgroup/memory.max", "536870912"),
            ("/sys/fs/cgroup/memory.swap.max", "0"),
            ("/sys/fs/cgroup/pids.max", "16"),
            ("/sys/fs/cgroup/pids.current", "1"),
        ];
        for (missing, _) in entries {
            let actual = |key: &str| {
                entries
                    .iter()
                    .find(|(path, _)| *path == key)
                    .unwrap()
                    .1
                    .to_owned()
            };
            HEIF.verify(|key| Ok(actual(key)))
                .expect("exact worker limits");
            assert!(
                HEIF.verify(|key| Ok(if key == missing {
                    "max".to_owned()
                } else {
                    actual(key)
                }))
                .is_err()
            );
            assert!(
                HEIF.verify(|key| {
                    if key == missing {
                        Err(io::ErrorKind::NotFound.into())
                    } else {
                        Ok(actual(key))
                    }
                })
                .is_err()
            );
        }
    }

    #[test]
    fn cpu_usage_must_be_unambiguous() {
        assert_eq!(usage("usage_usec 349\nuser_usec 30\n").unwrap().get(), 349);
        for stats in [
            "",
            "usage_usec 0",
            "usage_usec +4",
            "usage_usec 3\nusage_usec\t4",
            "usage_usec 4\nusage_usec",
            "usage_usec max",
            "usage_usec 3 4",
            "usage_usec 1\nusage_usec 2",
        ] {
            assert!(usage(stats).is_err());
        }
    }

    fn raster(key: &str) -> io::Result<String> {
        let value = match key {
            "/proc/self/cgroup" => "0::/",
            "/sys/fs/cgroup/cpu.max" => "10000 100000",
            "/sys/fs/cgroup/memory.max" | "/sys/fs/cgroup/memory.peak" => "67108864",
            "/sys/fs/cgroup/memory.swap.max" => "0",
            "/sys/fs/cgroup/pids.max" => "16",
            "/sys/fs/cgroup/pids.current" => "1",
            "/sys/fs/cgroup/cpu.stat" => "usage_usec 349",
            _ => return Err(io::ErrorKind::NotFound.into()),
        };
        Ok(value.to_owned())
    }

    const RASTER: WorkerLimits = WorkerLimits {
        cpu_quota_us: 10_000,
        memory_mib: 64,
    };

    #[test]
    fn report_checks_the_selected_profile_and_final_observations() {
        assert!(HEIF.start(raster).is_err());
        let lost = |key: &str| {
            if key == "/sys/fs/cgroup/cpu.max" {
                Ok("max 100000".to_owned())
            } else {
                raster(key)
            }
        };
        assert!(RASTER.start(raster).unwrap().finish(lost).is_err());
        let mut sample = RASTER.start(raster).unwrap();
        sample.checkpoint(raster).unwrap();
        sample.start = sample.start.checked_sub(Duration::from_micros(1)).unwrap();
        let report = sample.finish(raster).unwrap().to_string();
        assert!(report.starts_with("elapsed_us="));
        assert!(report.ends_with(" cpu_us=349 peak_bytes=67108864"));
    }

    #[test]
    fn checks_protection_after_collecting_counters() {
        let sample = RASTER.start(raster).unwrap();
        let changed = std::cell::Cell::new(false);
        let result = sample.finish(|key| {
            if key == "/sys/fs/cgroup/memory.peak" {
                changed.set(true);
            }
            if changed.get() && key == "/sys/fs/cgroup/pids.current" {
                return Ok("2".to_owned());
            }
            raster(key)
        });
        assert!(result.is_err());
    }

    #[test]
    fn refuses_missing_zero_or_excessive_peaks() {
        for value in ["", "0", "67108865", "+3", "max", "3 4"] {
            let result = RASTER.start(raster).unwrap().finish(|key| {
                if key == "/sys/fs/cgroup/memory.peak" {
                    Ok(value.to_owned())
                } else {
                    raster(key)
                }
            });
            assert!(result.is_err());
        }
    }

    #[test]
    fn deadline_is_exclusive() {
        assert!(check_time(JOB_LIMIT.checked_sub(Duration::from_nanos(1)).unwrap()).is_ok());
        assert_eq!(
            check_time(JOB_LIMIT).unwrap_err().kind(),
            io::ErrorKind::TimedOut
        );
    }
}
