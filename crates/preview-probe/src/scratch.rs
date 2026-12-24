// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Capacity trial on one disposable Linux tmpfs.

use std::io::Read;

use crate::ProbeResult;
use crate::admission::SCRATCH;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Contents {
    Empty,
    Occupied,
}

fn inspect<T>(mut entries: impl Iterator<Item = std::io::Result<T>>) -> std::io::Result<Contents> {
    match entries.next().transpose()? {
        None => Ok(Contents::Empty),
        Some(_) => Ok(Contents::Occupied),
    }
}

#[cfg(target_os = "linux")]
pub(super) fn contents() -> std::io::Result<Contents> {
    inspect(std::fs::read_dir("/scratch")?)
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
    if contents()? != Contents::Occupied {
        return Err("worker scratch control was invisible".into());
    }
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
    use super::{Contents, inspect};

    #[test]
    fn only_a_successfully_exhausted_directory_counts_as_empty() {
        use std::io::{Error, ErrorKind};

        assert_eq!(
            inspect(std::iter::empty::<std::io::Result<()>>()).unwrap(),
            Contents::Empty
        );
        let mut entries = [Ok(()), Err(Error::from(ErrorKind::PermissionDenied))].into_iter();
        assert_eq!(inspect(&mut entries).unwrap(), Contents::Occupied);
        let failure = inspect(entries).unwrap_err();
        assert_eq!(failure.kind(), ErrorKind::PermissionDenied);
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
