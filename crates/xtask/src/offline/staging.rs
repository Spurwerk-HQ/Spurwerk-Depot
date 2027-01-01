// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Private staging of the two installation probes and their saved images.

use std::fs;
use std::io;
use std::path::Path;
#[cfg(test)]
use std::path::PathBuf;

use super::compose::configuration;
use super::images::Role;
use super::{finish, tool};
use crate::CheckResult;

const ROLES: [Role; 2] = [Role::Gallery, Role::Preview];
const DIRECTORY: &str = "depot-offline-images";

pub(super) fn with_archives(
    source: &Path,
    configuration_dir: &Path,
    install: impl FnOnce(&Path) -> CheckResult,
) -> CheckResult {
    configuration::verify(configuration_dir)?;
    let root = source.join(DIRECTORY);
    create_private(&root)?;
    let result = stage(source, &root).and_then(|()| install(&root));
    finish(result, cleanup(&root))
}

fn create_private(root: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;

        fs::DirBuilder::new().mode(0o700).create(root)
    }
    #[cfg(not(unix))]
    fs::create_dir(root)
}

fn stage(source: &Path, root: &Path) -> CheckResult {
    for role in ROLES {
        let name = role.seed_name();
        let input = source.join(&name);
        tool::require_archive(&input)?;
        fs::copy(input, root.join(name))?;
    }
    Ok(())
}

fn cleanup(root: &Path) -> CheckResult {
    let mut failures = Vec::new();
    for role in ROLES {
        for name in [role.seed_name(), role.archive_name()] {
            match fs::remove_file(root.join(&name)) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => failures.push(format!("{name}: {error}")),
            }
        }
    }
    if let Err(error) = fs::remove_dir(root) {
        failures.push(format!("staging directory: {error}"));
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join(". ").into())
    }
}

#[cfg(test)]
pub(super) fn scratch(case: &str) -> io::Result<PathBuf> {
    use std::env;
    use std::process;

    let root = env::temp_dir().join(format!("depot-offline-{case}-{}", process::id()));
    create_private(&root)?;
    Ok(root)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::scratch;
    use crate::CheckResult;
    use crate::offline::compose::configuration::fixtures;

    #[test]
    fn refuses_missing_configuration_before_preparing_images() -> CheckResult {
        let source = scratch("missing-config")?.canonicalize()?;
        let inputs = ["gallery.tar", "preview-probe.tar"];
        for name in inputs {
            fs::write(source.join(name), name)?;
        }
        let mut prepared = false;
        let result = super::with_archives(&source, &source, |_| {
            prepared = true;
            Ok(())
        });
        for name in inputs {
            fs::remove_file(source.join(name))?;
        }
        fs::remove_dir(source)?;
        assert!(!prepared);
        assert!(result.is_err());
        Ok(())
    }

    #[test]
    fn refuses_an_existing_directory_and_rolls_back_a_partial_copy() -> CheckResult {
        let source = scratch("source")?;
        let root = source.join(super::DIRECTORY);
        let seed = source.join("gallery.tar");
        let existing = root.join("gallery.tar");
        fs::write(&seed, b"seed")?;
        super::create_private(&root)?;
        fs::write(&existing, b"keep")?;
        let unexpected = |_: &Path| panic!("installation requires both fresh copies");
        assert!(super::with_archives(&source, &fixtures(), unexpected).is_err());
        assert_eq!(fs::read(&existing)?, b"keep");
        fs::remove_file(existing)?;
        fs::remove_dir(&root)?;
        assert!(super::with_archives(&source, &fixtures(), unexpected).is_err());
        assert!(!root.try_exists()?);
        assert_eq!(fs::read(&seed)?, b"seed");
        fs::remove_file(seed)?;
        fs::remove_dir(source)?;
        Ok(())
    }

    #[test]
    fn reports_installation_and_cleanup_errors_together() -> CheckResult {
        let source = scratch("installation")?;
        let root = source.join(super::DIRECTORY);
        let inputs = ["gallery.tar", "preview-probe.tar"];
        for name in inputs {
            fs::write(source.join(name), name)?;
        }

        let error = super::with_archives(&source, &fixtures(), |staged| {
            for name in inputs {
                assert_eq!(fs::read(staged.join(name))?, name.as_bytes());
            }
            fs::write(staged.join("unrelated"), b"keep")?;
            Err("installation refused".into())
        })
        .expect_err("installation and removal must both fail");
        let report = error.to_string();
        assert!(report.contains("installation refused"), "{report}");
        assert!(report.contains("staging directory"), "{report}");
        for name in inputs {
            assert!(!root.join(name).try_exists()?);
            fs::remove_file(source.join(name))?;
        }
        fs::remove_file(root.join("unrelated"))?;
        fs::remove_dir(root)?;
        fs::remove_dir(source)?;
        Ok(())
    }

    #[test]
    fn cleanup_attempts_every_archive_and_preserves_unrelated_files() -> CheckResult {
        let root = scratch("cleanup")?;
        let blocked = [root.join("gallery.tar"), root.join("gallery.image.tar")];
        let removable = [
            root.join("preview-probe.tar"),
            root.join("preview-probe.image.tar"),
        ];
        let other = root.join("unrelated");
        for path in &blocked {
            fs::create_dir(path)?;
        }
        for path in &removable {
            fs::File::create_new(path)?;
        }
        fs::write(&other, b"keep")?;

        let result = super::cleanup(&root);
        let mut remaining = 0;
        for path in &removable {
            remaining += usize::from(path.try_exists()?);
        }
        let preserved = fs::read(&other)?;
        for path in &blocked {
            fs::remove_dir(path)?;
        }
        fs::remove_file(other)?;
        super::cleanup(&root)?;
        assert!(!root.try_exists()?);
        assert_eq!(preserved, b"keep");
        assert_eq!(remaining, 0, "a failed removal left other archives behind");
        let report = result
            .expect_err("blocked paths must fail cleanup")
            .to_string();
        for label in ["gallery.tar", "gallery.image.tar", "staging directory"] {
            assert!(report.contains(label), "missing {label} in {report}");
        }
        Ok(())
    }
}
