// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Single-binary scratch filesystem checks before image import.

#[cfg(test)]
mod tests;

use std::fs::File;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom};
use std::path::Path;

use super::{Role, bounded_member, require_archive, with_tar_output};
use crate::CheckResult;

pub(super) fn verify(path: &Path, role: Role) -> CheckResult {
    require_archive(path)?;
    let name = role.executable();
    let target = format!("{}-unknown-linux-musl", std::env::consts::ARCH);
    let source = Path::new("target").join(target).join("debug").join(name);
    require_archive(&source)?;
    let binary = File::open(source)?;
    let payload_len = binary.metadata()?.len();
    check_end(File::open(path)?, payload_len)?;
    let listing = with_tar_output(
        path,
        &[
            "--list",
            "--verbose",
            "--numeric-owner",
            "--full-time",
            "--utc",
            "--ignore-zeros",
        ],
        &[],
        bounded_member,
    )?;
    require_listing(str::from_utf8(&listing)?, name, payload_len)?;
    compare_member(path, name, binary)
}

/// Checks an executable or its containing filesystem without extracting to disk.
pub(super) fn compare_member(path: &Path, name: &str, expected: File) -> CheckResult {
    with_tar_output(
        path,
        &["--extract", "--to-stdout", "--ignore-zeros"],
        &[name],
        |payload| matches_binary(BufReader::new(expected), BufReader::new(payload)),
    )
}

fn check_end(mut archive: impl Read + Seek, payload_len: u64) -> CheckResult {
    // One ustar header, a block-aligned payload and exactly two zero blocks.
    const BLOCK: usize = 512;
    let block = u64::try_from(BLOCK)?;
    let start = payload_len.checked_add(block).ok_or("seed size overflow")?;
    let padding = (block - payload_len % block) % block;
    let expected = 2 * block + padding;
    let length = archive.seek(SeekFrom::End(0))?;
    if length.checked_sub(start) != Some(expected) {
        return Err("unexpected seed archive length".into());
    }
    archive.seek(SeekFrom::Start(start))?;
    let mut buffer = [0; 3 * BLOCK];
    let tail = buffer
        .get_mut(..usize::try_from(expected)?)
        .ok_or("seed padding overflow")?;
    archive.read_exact(tail)?;
    if tail.iter().any(|&byte| byte != 0) {
        return Err("non-zero seed padding or end blocks".into());
    }
    Ok(())
}

fn require_listing(listing: &str, name: &str, length: u64) -> CheckResult {
    let line = listing
        .strip_suffix('\n')
        .ok_or("incomplete seed listing")?;
    let mut fields = line.split_ascii_whitespace();
    let [mode, owner, size, date, time, file] = std::array::from_fn(|_| fields.next());
    if line.contains(['\n', '\r'])
        || mode != Some("-r-xr-xr-x")
        || owner != Some("0/0")
        || size.and_then(|value| value.parse::<u64>().ok()) != Some(length)
        || date != Some("1970-01-01")
        || time != Some("00:00:00")
        || file != Some(name)
        || fields.next().is_some()
    {
        return Err("expected only the selected read-only executable in the seed".into());
    }
    Ok(())
}

fn matches_binary(mut expected: impl BufRead, mut observed: impl BufRead) -> CheckResult {
    loop {
        let left = expected.fill_buf()?;
        let right = observed.fill_buf()?;
        let count = left.len().min(right.len());
        if count == 0 && left.len() == right.len() {
            return Ok(());
        }
        if count == 0 || left.get(..count) != right.get(..count) {
            return Err("archive member differs from the verified input".into());
        }
        expected.consume(count);
        observed.consume(count);
    }
}
