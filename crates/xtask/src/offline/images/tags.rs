// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Local image names and identity checks for the disposable installation.

use std::num::NonZeroU64;
use std::process::Command;

use super::Engine;
use super::identity::Identity;
use crate::CheckResult;
use crate::offline;

/// Requires the exact local trial tag to be unused.
pub(super) fn require_free(
    engine: Engine,
    tag: &str,
    run: impl FnOnce(&mut Command) -> CheckResult<String>,
) -> CheckResult {
    let found = run(engine
        .command()
        .args(["image", "ls", "--all", "--quiet", "--filter"])
        .arg(format!("reference={tag}")))?;
    if !found.is_empty() {
        return Err(format!("{engine:?} image name is occupied: {tag}").into());
    }
    Ok(())
}

/// Checks image identity before use and again immediately before removing the tag.
///
/// # Errors
/// Refuses removal on a failed check and reports both trial and cleanup failures.
pub(super) fn with_verified<T>(
    engine: Engine,
    identity: &Identity,
    id: &str,
    host: &str,
    mut run: impl FnMut(&mut Command) -> CheckResult<String>,
    operation: impl FnOnce(NonZeroU64) -> CheckResult<T>,
) -> CheckResult<T> {
    let tag = identity.tag.as_str();
    let mut verify = || {
        let report = run(engine.command().args(["image", "inspect", tag]))?;
        identity.check_image(&report, host, id)
    };
    let result = match verify()? {
        Some(size) => operation(size),
        None => Err("expected a positive image size in bytes".into()),
    };
    let cleanup = verify().and_then(|_| {
        run(engine.command().args(["rmi", "--no-prune", tag]))?;
        require_free(engine, tag, run)
    });
    offline::finish(result, cleanup)
}
