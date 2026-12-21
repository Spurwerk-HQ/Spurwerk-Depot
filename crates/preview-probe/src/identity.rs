// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Local process and mount evidence for the combined Linux limit trial.

use std::io::Read;

use spwk_depot_preview_policy::api::{Check, Isolation};

use crate::ProbeResult;
use crate::{caps, links, scratch};

pub(super) const ACCOUNT: &str = "65532";

#[derive(Clone, Copy, Debug)]
pub(super) struct Snapshot {
    read_only_root: Check,
}

impl Snapshot {
    pub(super) fn isolation(self) -> Isolation {
        // The task cannot attest to the engine's privilege or network settings.
        Isolation {
            read_only_root: self.read_only_root,
            ..Isolation::default()
        }
    }
}

pub(super) fn observe(
    mounts: impl Read,
    mut read: impl FnMut(&str) -> ProbeResult<String>,
) -> ProbeResult<Snapshot> {
    let mountinfo = scratch::mount(mounts)?;
    check_mounts(&mountinfo)?;
    process(&read("/proc/self/status")?)?;
    links::verify(&read("/proc/self/net/dev")?, read)?;
    Ok(Snapshot {
        read_only_root: Check::Verified,
    })
}

fn field<'a>(status: &'a str, key: &str) -> ProbeResult<&'a str> {
    let mut values = status.lines().filter_map(|line| line.strip_prefix(key));
    match (values.next(), values.next()) {
        (Some(value), None) => Ok(value.trim_ascii()),
        _ => Err("missing or ambiguous worker status field".into()),
    }
}

fn process(status: &str) -> ProbeResult<()> {
    // Linux proc, section 1.1. Real, effective, saved and filesystem IDs.
    const CREDENTIALS: [&str; 4] = [ACCOUNT; 4];
    const EMPTY_MASK: &str = "0000000000000000";
    const SECCOMP_MODE_FILTER: &str = "2";

    if !status.ends_with('\n') {
        return Err("incomplete worker status".into());
    }
    for key in ["Uid:", "Gid:"] {
        if field(status, key)?.split_ascii_whitespace().ne(CREDENTIALS) {
            return Err("unexpected worker identity".into());
        }
    }
    if !matches!(field(status, "Groups:")?, "" | ACCOUNT) {
        return Err("unexpected supplementary group".into());
    }
    for key in ["CapInh:", "CapPrm:", "CapEff:", "CapBnd:", "CapAmb:"] {
        if field(status, key)? != EMPTY_MASK {
            return Err("expected empty worker capabilities".into());
        }
    }
    if field(status, "NoNewPrivs:")? != "1" {
        return Err("worker privilege escalation is not blocked".into());
    }
    let filters = caps::decimal(field(status, "Seccomp_filters:")?);
    if field(status, "Seccomp:")? != SECCOMP_MODE_FILTER
        || !filters.is_some_and(|count| count > 0 && u32::try_from(count).is_ok())
    {
        return Err("expected active worker syscall filtering".into());
    }
    Ok(())
}

fn check_mounts(mountinfo: &str) -> ProbeResult<()> {
    let mut root = None;
    for line in mountinfo.lines() {
        let mut fields = line.split_ascii_whitespace();
        let point = fields.nth(4).ok_or("missing worker mount point")?;
        if point == "/dev/shm" || point.starts_with("/dev/shm/") {
            return Err("unexpected worker shared memory mount".into());
        }
        if point == "/" && root.replace(fields).is_some() {
            return Err("duplicate worker root mount".into());
        }
    }
    let mut fields = root.ok_or("missing worker root mount")?;
    // The per-mount mode can differ from the backing filesystem's superblock mode.
    let mut options = fields
        .next()
        .ok_or("missing worker root options")?
        .split(',');
    if options.next() != Some("ro")
        || options.any(|flag| matches!(flag, "" | "rw" | "ro"))
        || !fields.any(|field| field == "-")
        || fields.count() != 3
    {
        return Err("expected a single read-only worker root mount".into());
    }
    Ok(())
}

#[cfg(test)]
pub(super) mod tests {
    use super::Snapshot;

    const STATUS: &str = "Uid:\t65532 65532 65532 65532\n\
        Gid:\t65532 65532 65532 65532\n\
        Groups:\t65532\n\
        CapInh:\t0000000000000000\n\
        CapPrm:\t0000000000000000\n\
        CapEff:\t0000000000000000\n\
        CapBnd:\t0000000000000000\n\
        CapAmb:\t0000000000000000\n\
        NoNewPrivs:\t1\n\
        Seccomp:\t2\n\
        Seccomp_filters:\t1\n";
    const ROOT: &str = "72 1 0:23 / / ro,relatime - overlay overlay rw\n";
    const SCRATCH: &str =
        "81 72 0:27 / /scratch rw,nodev,nosuid,noexec - tmpfs tmpfs rw,size=1024k\n";
    const HEADERS: &str = "Inter-| Receive | Transmit\n \
        face |bytes packets errs drop fifo frame compressed multicast|bytes packets errs drop \
        fifo colls carrier compressed\n";
    const DEVICE: &str = "local: 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0\n";

    fn trial(status: &str, root: &str, devices: &str, flags: &str) -> crate::ProbeResult<Snapshot> {
        let mountinfo = format!("{root}{SCRATCH}");
        super::observe(mountinfo.as_bytes(), |path| match path {
            "/proc/self/status" => Ok(status.into()),
            "/proc/self/net/dev" => Ok(format!("{HEADERS}{devices}")),
            "/sys/class/net/local/flags" => Ok(flags.into()),
            "/sys/class/net/dormant/flags" => Ok("0x90\n".into()),
            "/sys/class/net/enabled/flags" => Ok("0x1003\n".into()),
            "/sys/class/net/second/flags" => Ok("0x9\n".into()),
            _ => Err("unexpected file".into()),
        })
    }

    pub(crate) fn complete() -> Snapshot {
        trial(STATUS, ROOT, DEVICE, "0x9\n").unwrap()
    }

    #[test]
    fn only_the_read_only_root_is_proven() {
        use spwk_depot_preview_policy::api::{Check, Isolation};
        assert_eq!(
            complete().isolation(),
            Isolation {
                read_only_root: Check::Verified,
                ..Isolation::default()
            }
        );
    }

    #[test]
    fn exact_process_evidence_allows_disabled_devices() {
        let devices = format!("{DEVICE}{}", DEVICE.replace("local", "dormant"));
        trial(STATUS, ROOT, &devices, "0x10049\n").unwrap();
        let no_groups = STATUS.replace("Groups:\t65532", "Groups:\t");
        trial(&no_groups, ROOT, DEVICE, "0x9\n").unwrap();
    }

    #[test]
    fn every_required_field_must_be_present_once() {
        for field in STATUS.split_inclusive('\n') {
            let removed = STATUS.replace(field, "");
            let duplicate = format!("{STATUS}{field}");
            assert!(trial(&removed, ROOT, DEVICE, "0x9\n").is_err(), "{field}");
            assert!(trial(&duplicate, ROOT, DEVICE, "0x9\n").is_err(), "{field}");
        }
    }

    #[test]
    fn incomplete_or_wrong_credentials_are_refused() {
        for (from, to) in [
            ("65532 65532 65532 65532", "65532 65532 65532"),
            ("Uid:\t65532", "Uid:\t65531"),
            ("Gid:\t65532", "Gid:\t0"),
            ("Groups:\t65532", "Groups:\t65532 0"),
            ("NoNewPrivs:\t1", "NoNewPrivs:\t0"),
            ("NoNewPrivs:\t1", "NoNewPrivs:\t1 1"),
        ] {
            let status = STATUS.replace(from, to);
            assert!(trial(&status, ROOT, DEVICE, "0x9\n").is_err(), "{to}");
        }
    }

    #[test]
    fn each_capability_set_requires_a_complete_empty_mask() {
        for field in STATUS.lines().filter(|line| line.starts_with("Cap")) {
            for mask in ["0000000000000001", "000000000000000", "invalid"] {
                let status = STATUS.replace(field, &field.replace("0000000000000000", mask));
                assert!(trial(&status, ROOT, DEVICE, "0x9\n").is_err(), "{field}");
            }
        }
    }

    #[test]
    fn requires_filter_mode_and_an_active_filter_count() {
        let stacked = STATUS.replace("Seccomp_filters:\t1", "Seccomp_filters:\t2");
        trial(&stacked, ROOT, DEVICE, "0x9\n").unwrap();
        for (key, values) in [
            ("Seccomp:\t2", ["0", "1", "3", "2 2", "+2"]),
            (
                "Seccomp_filters:\t1",
                ["0", "+1", "-1", "1 1", "4294967296"],
            ),
        ] {
            for value in values {
                let (name, _) = key.split_once('\t').unwrap();
                let status = STATUS.replace(key, &format!("{name}\t{value}"));
                assert!(
                    trial(&status, ROOT, DEVICE, "0x9\n").is_err(),
                    "{key} {value}"
                );
            }
        }
    }

    #[test]
    fn require_one_read_only_root_mount() {
        for root in [
            String::new(),
            format!("{ROOT}{ROOT}"),
            format!("{ROOT}82 72 0:28 /\n"),
            ROOT.replace("ro,", "rw,"),
            ROOT.replace("ro,", "ro,rw,"),
            ROOT.replace("ro,", "ro,ro,"),
            ROOT.replace(" - ", " "),
            ROOT.replace(" / / ", " / /elsewhere "),
        ] {
            assert!(trial(STATUS, &root, DEVICE, "0x9\n").is_err(), "{root}");
        }
    }

    #[test]
    fn refuses_shared_memory_mounts_regardless_of_order_or_access_mode() {
        for path in ["/dev/shm", "/dev/shm/nested"] {
            for mode in ["ro", "rw"] {
                let mount = format!("82 72 0:28 / {path} {mode} - tmpfs shm rw\n");
                for layout in [format!("{ROOT}{mount}"), format!("{mount}{ROOT}")] {
                    assert!(trial(STATUS, &layout, DEVICE, "0x9\n").is_err(), "{layout}");
                }
            }
        }
        let other = format!("{ROOT}82 72 0:28 /dev/shm /dev/shm-other ro - tmpfs shm rw\n");
        trial(STATUS, &other, DEVICE, "0x9\n").unwrap();
    }

    #[test]
    fn credentials_must_come_from_a_complete_record() {
        let partial = STATUS.trim_end();
        assert!(trial(partial, ROOT, DEVICE, "0x9\n").is_err());
    }

    #[test]
    fn loopback_cannot_hide_a_second_enabled_link() {
        for other in ["enabled", "second"] {
            let alternative = DEVICE.replace("local", other);
            for devices in [
                format!("{alternative}{DEVICE}"),
                format!("{DEVICE}{alternative}"),
            ] {
                assert!(trial(STATUS, ROOT, &devices, "0x9\n").is_err());
            }
        }
    }

    #[test]
    fn require_unambiguous_links_and_readable_flags() {
        for devices in [
            String::new(),
            format!("{DEVICE}{DEVICE}"),
            DEVICE.replace("local", "unknown"),
            DEVICE.replace("local", "../local"),
            DEVICE.replace("local", ".."),
            DEVICE.replace("0 0", "0"),
        ] {
            assert!(trial(STATUS, ROOT, &devices, "0x9\n").is_err());
        }
        for flags in ["0x1\n", "0x8\n", "0x9", "0xg\n", "0x9\n0x9\n", "0\n"] {
            assert!(trial(STATUS, ROOT, DEVICE, flags).is_err(), "{flags}");
        }
    }
}
