// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Single-pass verification of the worker's bounded Linux mount snapshot.

use std::io::Read;

use crate::ProbeResult;
use crate::admission::SCRATCH;
use crate::probe;

pub(super) fn verify(input: impl Read) -> ProbeResult<()> {
    const MAX_MOUNT_BYTES: u64 = 64 * 1024;
    let text = probe::bounded_text(input, MAX_MOUNT_BYTES)?;
    if !text.ends_with('\n') {
        return Err("incomplete worker mount information".into());
    }
    let mut root = None;
    let mut scratch = None;
    for line in text.lines() {
        let mut fields = line.split_ascii_whitespace();
        let source_root = fields.nth(3);
        let point = fields.next().ok_or("missing worker mount point")?;
        match point {
            "/" if root.is_none() => root = Some(fields),
            "/" => return Err("duplicate worker root mount".into()),
            "/scratch" if scratch.is_none() && source_root == Some("/") => scratch = Some(fields),
            "/scratch" => return Err("invalid /scratch tmpfs".into()),
            _ if point.starts_with("/scratch/") => {
                return Err("unexpected mount below /scratch".into());
            }
            _ if point == "/dev/shm" || point.starts_with("/dev/shm/") => {
                return Err("unexpected worker shared memory mount".into());
            }
            _ => (),
        }
    }
    check_tmpfs(scratch.ok_or("missing private /scratch tmpfs")?)?;
    check_root(root.ok_or("missing worker root mount")?)
}

fn check_root(mut fields: std::str::SplitAsciiWhitespace<'_>) -> ProbeResult<()> {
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

fn writable(options: &str, required: &[&str]) -> bool {
    let mut flags = options.split(',');
    flags.next() == Some("rw")
        && required
            .iter()
            .all(|flag| flags.clone().filter(|value| value == flag).count() == 1)
        && !flags.any(|flag| matches!(flag, "" | "rw" | "ro" | "exec" | "dev" | "suid"))
}

fn check_tmpfs(mut fields: std::str::SplitAsciiWhitespace<'_>) -> ProbeResult<()> {
    // Linux proc, section 3.5. Optional fields precede the separator.
    let options = fields.next().ok_or("missing /scratch options")?;
    if !writable(options, &["noexec", "nodev", "nosuid"])
        || !fields.any(|value| value == "-")
        || fields.next() != Some("tmpfs")
    {
        return Err("invalid /scratch tmpfs".into());
    }
    let storage = fields.nth(1).ok_or("missing /scratch storage options")?;
    if fields.next().is_some() || !writable(storage, &[]) {
        return Err("invalid /scratch storage options".into());
    }
    let size = format!("size={}k", SCRATCH.0 / 1024);
    let mut sizes = storage
        .split(',')
        .filter(|value| value.starts_with("size="));
    if sizes.next() != Some(size.as_str()) || sizes.next().is_some() {
        return Err("unexpected /scratch size".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    fn verify(layout: &str) -> crate::ProbeResult<()> {
        let snapshot = format!("72 1 0:23 / / ro,relatime - overlay overlay rw\n{layout}");
        super::verify(snapshot.as_bytes())
    }

    const MOUNT: &str = "81 72 0:27 / /scratch rw,nodev,nosuid,noexec - tmpfs tmpfs rw,size=1024k";

    #[test]
    fn refuses_any_mount_below_the_capacity_probe() {
        for target in ["/scratch/.capacity", "/scratch/cache", "/scratch/a/b"] {
            for mode in ["ro", "rw"] {
                let child = format!("82 81 0:28 / {target} {mode} - tmpfs tmpfs rw");
                for layout in [format!("{child}\n{MOUNT}\n"), format!("{MOUNT}\n{child}\n")] {
                    assert!(verify(&layout).is_err(), "{layout}");
                }
            }
        }
        let sibling = "82 72 0:28 /scratch/a /scratch-other ro - tmpfs /scratch/b rw";
        let layout = format!("{MOUNT}\n{sibling}\n");
        assert!(verify(&layout).is_ok());
    }

    #[test]
    fn rejects_incomplete_and_contradictory_scratch_evidence() {
        let line = format!("{MOUNT}\n");
        assert!(verify(MOUNT).is_err());
        for text in [
            line.replace("rw,nodev", "rw,ro,nodev"),
            line.replace("noexec", "noexec,exec"),
            line.replace("nodev", "nodev,dev"),
            line.replace("nosuid", "nosuid,suid"),
            line.replace("nodev", "nodev,nodev"),
            line.replace("rw,size", "ro,size"),
            line.replace("rw,size", "rw,ro,size"),
            line.replace("1024k", "1024k extra"),
        ] {
            assert!(verify(&text).is_err(), "{text}");
        }
        let optional = line.replace(" - ", " unbindable - ");
        assert!(verify(&optional).is_ok());
    }

    #[test]
    fn only_a_single_bounded_non_executable_tmpfs_can_be_tested() {
        let line = format!("{MOUNT}\n");
        assert!(verify(&line).is_ok());
        for text in [
            String::new(),
            format!("{line}{line}"),
            format!("{line}{}\n", " ".repeat(65_536)),
            line.replace("/scratch", "/scratch-two"),
            line.replace(" / ", " /subdir "),
            line.replace("tmpfs", "ext4"),
            line.replace("nodev", "dev"),
            line.replace("nosuid", "suid"),
            line.replace("noexec", "exec"),
            line.replace("rw", "ro"),
            line.replace("1024k", "2048k"),
            line.replace("1024k", "1024k,size=2048k"),
        ] {
            assert!(verify(&text).is_err());
        }
    }
}
