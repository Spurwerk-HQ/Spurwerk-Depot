// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Kernel cgroup v2 settings and resource counters for the isolated process.

use std::io;

pub(super) fn verify(read: impl Fn(&str) -> io::Result<String>) -> io::Result<()> {
    for (path, expected) in [
        ("/proc/self/cgroup", "0::/"),
        ("/sys/fs/cgroup/cpu.max", "100000 100000"),
        ("/sys/fs/cgroup/memory.max", "536870912"),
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

pub(super) fn usage(stats: &str) -> io::Result<u64> {
    let mut counters = stats
        .lines()
        .filter_map(|line| line.strip_prefix("usage_usec "));
    let (Some(value), None) = (counters.next(), counters.next()) else {
        return Err(io::Error::other("expected exactly one CPU usage counter"));
    };
    value.parse().map_err(io::Error::other)
}

#[cfg(test)]
mod tests {
    use super::{usage, verify};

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
            verify(|key| Ok(actual(key))).expect("exact worker limits");
            assert!(
                verify(|key| Ok(if key == missing {
                    "max".to_owned()
                } else {
                    actual(key)
                }))
                .is_err()
            );
            assert!(
                verify(|key| {
                    if key == missing {
                        Err(std::io::ErrorKind::NotFound.into())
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
        assert_eq!(usage("usage_usec 349\nuser_usec 30\n").unwrap(), 349);
        for stats in [
            "",
            "usage_usec max",
            "usage_usec 3 4",
            "usage_usec 1\nusage_usec 2",
        ] {
            assert!(usage(stats).is_err());
        }
    }
}
