// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Compare the staged Compose input with the reviewed fixture without parsing it.

use std::fs::File;
use std::io::Read;
use std::path::Path;

use crate::CheckResult;

pub(super) const NAME: &str = "compose.i0.json";
const REVIEWED: &[u8] = include_bytes!("../../../../fixtures/compose.i0.json");

/// Requires the original regular file below the canonical staging directory.
pub(in crate::offline) fn verify(directory: &Path) -> CheckResult {
    let path = directory.join(NAME);
    if !path.symlink_metadata()?.is_file() || path.canonicalize()? != path {
        return Err("expected a regular staged Compose configuration".into());
    }
    let mut file = File::open(path)?;
    let mut bytes = [0; REVIEWED.len()];
    file.read_exact(&mut bytes)?;
    if bytes != REVIEWED || file.read(&mut [0])? != 0 {
        return Err("staged Compose configuration changed".into());
    }
    Ok(())
}

#[cfg(test)]
pub(in crate::offline) fn fixtures() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .canonicalize()
        .expect("reviewed fixture directory")
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::{NAME, REVIEWED, verify};
    use crate::CheckResult;
    use crate::offline::staging::scratch;

    #[test]
    fn only_the_complete_reviewed_file_passes() -> CheckResult {
        let directory = scratch("compose-file")?.canonicalize()?;
        let path = directory.join(NAME);
        assert!(verify(&directory).is_err());
        fs::create_dir(&path)?;
        assert!(verify(&directory).is_err());
        fs::remove_dir(&path)?;
        for length in [0, 1, REVIEWED.len() - 1] {
            fs::write(&path, &REVIEWED[..length])?;
            assert!(verify(&directory).is_err(), "accepted {length} bytes");
        }
        let mut extended = REVIEWED.to_vec();
        extended.push(b'\n');
        fs::write(&path, extended)?;
        assert!(verify(&directory).is_err());
        fs::write(&path, REVIEWED)?;
        verify(&directory)?;
        fs::remove_file(path)?;
        fs::remove_dir(directory)?;
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn rejects_a_link_even_if_the_bytes_match() -> CheckResult {
        use std::os::unix::fs::symlink;

        let directory = scratch("compose-link")?.canonicalize()?;
        let target = directory.join("original");
        let alias = directory.join(NAME);
        fs::write(&target, REVIEWED)?;
        symlink(&target, &alias)?;
        assert!(verify(&directory).is_err());
        fs::remove_file(alias)?;
        fs::remove_file(target)?;
        fs::remove_dir(directory)?;
        Ok(())
    }
}
