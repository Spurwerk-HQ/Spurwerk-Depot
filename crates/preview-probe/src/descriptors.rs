// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Check the idle worker's open descriptors without looking up their targets.

use std::ffi::OsString;
use std::io;

use crate::ProbeResult;

#[derive(Clone, Copy, Debug)]
enum Layout {
    Standard,
    WithDuplicate,
}

#[derive(Clone, Copy, Debug)]
enum Stream {
    Pipe,
    Character(u64),
    Other,
}

impl Stream {
    fn verify(self) -> ProbeResult<()> {
        // Linux encodes /dev/null as major 1, minor 3.
        const NULL_DEVICE: u64 = 0x103;
        match self {
            Self::Pipe | Self::Character(NULL_DEVICE) => Ok(()),
            Self::Character(_) | Self::Other => Err("unexpected worker stream type".into()),
        }
    }
}

fn verify_table(
    expected: Layout,
    names: impl IntoIterator<Item = io::Result<OsString>>,
) -> ProbeResult<()> {
    // The directory iterator itself holds the first free descriptor.
    let control = match expected {
        Layout::Standard => None,
        Layout::WithDuplicate => Some("4"),
    };
    let mut required = [Some("0"), Some("1"), Some("2"), Some("3"), control];
    for name in names {
        let name = name?;
        let slot = required
            .iter_mut()
            .find(|slot| slot.is_some_and(|expected| name == expected))
            .ok_or("unexpected worker descriptor")?;
        *slot = None;
    }
    if required.iter().any(Option::is_some) {
        return Err("incomplete worker descriptor table".into());
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn inspect(expected: Layout) -> ProbeResult<()> {
    let directory = std::fs::read_dir("/proc/self/fd")?;
    verify_table(
        expected,
        directory.map(|entry| entry.map(|item| item.file_name())),
    )
}

#[cfg(target_os = "linux")]
fn check_stream(stream: impl std::os::fd::AsFd) -> ProbeResult<()> {
    use std::fs::File;
    use std::os::fd::AsRawFd as _;
    use std::os::unix::fs::{FileTypeExt as _, MetadataExt as _};

    const FIRST_FREE: i32 = 3;
    let duplicate = File::from(stream.as_fd().try_clone_to_owned()?);
    if duplicate.as_raw_fd() != FIRST_FREE {
        return Err("unexpected descriptor after closing worker inspection".into());
    }
    let metadata = duplicate.metadata()?;
    let kind = metadata.file_type();
    let stream = if kind.is_fifo() {
        Stream::Pipe
    } else if kind.is_char_device() {
        Stream::Character(metadata.rdev())
    } else {
        Stream::Other
    };
    stream.verify()?;
    inspect(Layout::WithDuplicate)
}

#[cfg(target_os = "linux")]
pub(super) fn verify() -> ProbeResult<()> {
    inspect(Layout::Standard)?;
    check_stream(io::stdin())?;
    check_stream(io::stdout())?;
    check_stream(io::stderr())?;
    inspect(Layout::Standard)
}

#[cfg(test)]
mod tests {
    use super::{Layout, Stream};
    use crate::ProbeResult;

    fn check(expected: Layout, names: &[&str]) -> ProbeResult<()> {
        super::verify_table(expected, names.iter().map(|name| Ok((*name).into())))
    }

    #[test]
    fn requires_each_standard_stream_and_the_directory_handle_once() {
        let mut names = ["0", "1", "2", "3"];
        for _ in 0..names.len() {
            names.rotate_left(1);
            check(Layout::Standard, &names).unwrap();
            let (_, rest) = names.split_first().unwrap();
            assert!(check(Layout::Standard, rest).is_err());
            for extra in ["0", "1", "2", "3", "4", "9", "03", "300", ""] {
                let extended = [names.as_slice(), &[extra]].concat();
                assert!(check(Layout::Standard, &extended).is_err());
            }
        }
        assert!(check(Layout::Standard, &["0", "1", "2", "3", "4"]).is_err());
        assert!(check(Layout::Standard, &["900", "0", "1", "2", "3"]).is_err());
    }

    #[test]
    fn a_duplicate_must_be_visible_only_during_the_control() {
        let ordinary = ["1", "3", "2", "0"];
        let held = ["4", "2", "0", "1", "3"];
        check(Layout::Standard, &ordinary).unwrap();
        check(Layout::WithDuplicate, &held).unwrap();
        assert!(check(Layout::Standard, &held).is_err());
        assert!(check(Layout::WithDuplicate, &ordinary).is_err());
        assert!(check(Layout::WithDuplicate, &["4", "4", "2", "0", "1", "3"]).is_err());
    }

    #[test]
    fn a_directory_error_after_the_expected_entries_fails_the_check() {
        let entries = ["0", "1", "2", "3"].map(|name| Ok(name.into()));
        let failure = std::io::Error::other("unavailable");
        assert!(
            super::verify_table(Layout::Standard, entries.into_iter().chain([Err(failure)]))
                .is_err()
        );
    }

    #[test]
    fn only_pipes_and_the_null_device_are_allowed_as_streams() {
        Stream::Pipe.verify().unwrap();
        Stream::Character(0x103).verify().unwrap();
        for other in [0, 3, 0x105, 0x503, 0x1_0103] {
            assert!(Stream::Character(other).verify().is_err());
        }
        Stream::Other.verify().unwrap_err();
    }
}
