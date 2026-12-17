// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Capacity trial on one disposable Linux tmpfs.

use std::io::Read;

use crate::ProbeResult;
use crate::admission::SCRATCH;
use crate::probe;

pub(super) fn mount(input: impl Read) -> ProbeResult<String> {
    const MAX_MOUNT_BYTES: u64 = 64 * 1024;
    let text = probe::bounded_text(input, MAX_MOUNT_BYTES)?;
    // Linux proc, section 3.5. Optional fields precede the separator.
    let mut mounts = text
        .lines()
        .filter(|line| line.split_ascii_whitespace().nth(4) == Some("/scratch"));
    let line = mounts.next().ok_or("missing private /scratch tmpfs")?;
    let mut fields = line.split_ascii_whitespace();
    let root = fields.nth(3);
    let options = fields.nth(1).ok_or("missing /scratch options")?;
    if mounts.next().is_some()
        || root != Some("/")
        || !["rw", "noexec", "nodev", "nosuid"]
            .iter()
            .all(|flag| options.split(',').any(|value| value == *flag))
        || !fields.any(|value| value == "-")
        || fields.next() != Some("tmpfs")
    {
        return Err("invalid /scratch tmpfs".into());
    }
    let size = format!("size={}k", SCRATCH.0 / 1024);
    let storage = fields.nth(1).ok_or("missing /scratch storage options")?;
    let mut sizes = storage
        .split(',')
        .filter(|value| value.starts_with("size="));
    if sizes.next() != Some(size.as_str()) || sizes.next().is_some() {
        return Err("unexpected /scratch size".into());
    }
    Ok(text)
}

fn fill(output: &mut impl std::io::Write) -> ProbeResult<()> {
    use std::io::{self, ErrorKind};

    let mut source = io::repeat(1).take(SCRATCH.0);
    if io::copy(&mut source, output)? != SCRATCH.0 {
        return Err("short write to /scratch".into());
    }
    match output.write(&[1]) {
        Err(error) if error.kind() == ErrorKind::StorageFull => Ok(()),
        Err(error) => Err(error.into()),
        Ok(_) => Err("expected /scratch to be full".into()),
    }
}

#[cfg(target_os = "linux")]
pub(super) fn measure() -> ProbeResult<()> {
    use std::fs::{self, File};

    const PATH: &str = "/scratch/.capacity";
    let mut file = File::create_new(PATH)?;
    fs::remove_file(PATH)?;
    fill(&mut file)?;
    file.sync_data()?;
    if file.metadata()?.len() != SCRATCH.0 {
        return Err("unexpected /scratch file length".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_a_single_bounded_non_executable_tmpfs_can_be_tested() {
        let line = "81 72 0:27 / /scratch rw,nodev,nosuid,noexec - tmpfs tmpfs rw,size=1024k";
        assert!(super::mount(line.as_bytes()).is_ok());
        for text in [
            String::new(),
            format!("{line}\n{line}"),
            format!("{line}\n{}", " ".repeat(65_536)),
            line.replace("/scratch", "/scratch-two"),
            line.replace(" / ", " /subdir "),
            line.replace("tmpfs", "ext4"),
            line.replace("nodev", "dev"),
            line.replace("nosuid", "suid"),
            line.replace("noexec", "exec"),
            line.replace("rw", "ro"),
            line.replace("1024k", "2048k"),
            format!("{line},size=2048k"),
        ] {
            assert!(super::mount(text.as_bytes()).is_err());
        }
    }

    #[test]
    fn only_a_full_mebibyte_followed_by_enospc_is_evidence() {
        use std::io::{self, ErrorKind, Write};

        struct Disk {
            capacity: usize,
            refusal: ErrorKind,
        }

        impl Write for Disk {
            fn write(&mut self, data: &[u8]) -> io::Result<usize> {
                if self.capacity == 0 {
                    return Err(self.refusal.into());
                }
                let allowed = self.capacity.min(data.len());
                self.capacity -= allowed;
                Ok(allowed)
            }

            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }

        let attempt = |capacity, refusal| super::fill(&mut Disk { capacity, refusal });
        assert!(attempt(1_048_576, ErrorKind::StorageFull).is_ok());
        assert!(attempt(1_048_575, ErrorKind::StorageFull).is_err());
        assert!(attempt(1_048_576, ErrorKind::PermissionDenied).is_err());
        let mut unbounded = Disk {
            capacity: 2_097_152,
            refusal: ErrorKind::StorageFull,
        };
        assert!(super::fill(&mut unbounded).is_err());
        assert_eq!(unbounded.capacity, 1_048_575);
    }
}
