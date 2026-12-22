// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A consistent database dump and external original during a concurrent change.

use std::process::Command;

use crate::cluster::{Cluster, Profile};
use crate::session::Login;
use crate::{Trial, verified};

fn with_archive(profile: Profile, script: &str) -> String {
    let path = match profile {
        Profile::Provided => "\\set archive_path /var/lib/postgresql/provided-100.bin",
        Profile::Bundled => "\\set archive_path /var/lib/postgresql/archive-100.bin",
    };
    format!("{path}\n{script}")
}

/// Restricts the provided database dump to Depot's schema.
pub(super) fn dump(cluster: &Cluster, profile: Profile, path: &str) -> Command {
    let mut command = cluster.command("pg_dump");
    command.args(["--username=depot_owner", "--no-password", "--format=custom"]);
    if let Profile::Provided = profile {
        command.arg("--schema=depot");
    }
    command.args(["--file", path, "--dbname", profile.source()]);
    command
}

/// Keeps a read-only snapshot open across the change, file copy and dump.
///
/// # Errors
/// Returns an error if the original changes in the snapshot or any operation fails.
pub(super) fn capture(
    cluster: &Cluster,
    profile: Profile,
    path: &str,
    change: impl FnOnce(&Cluster) -> Trial,
) -> Trial {
    let database = profile.source();
    let mut observer = cluster.login(database, Login::Migration)?;
    observer.write(
        "BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY;
         SELECT pg_export_snapshot(); SELECT storage_id FROM depot.original;",
    )?;
    let snapshot = observer.row()?;
    if observer.row()? != "100" {
        return Err("snapshot must identify the original attachment".into());
    }
    change(cluster)?;
    cluster.expect(database, include_str!("../sql/replace-original.sql"), "")?;
    observer.write("SELECT storage_id FROM depot.original;")?;
    if observer.row()? != "100" {
        return Err("snapshot reference changed during backup".into());
    }
    let copy = with_archive(profile, include_str!("../sql/archive-original.sql"));
    cluster.expect("postgres", &copy, "")?;
    verified(
        dump(cluster, profile, path)
            .args(["--snapshot", &snapshot])
            .output()?,
    )?;
    observer.write("COMMIT;")?;
    observer.finish()?;
    Ok(())
}

/// Checks both references and file contents without retaining large objects.
///
/// # Errors
/// Returns an error on missing, stale or inconsistent data.
pub(super) fn verify(cluster: &Cluster, profile: Profile) -> Trial {
    let sql = with_archive(profile, include_str!("../sql/verify-original.sql"));
    cluster.expect(profile.source(), &sql, "101|replacement")?;
    cluster.expect(profile.recovery_target(), &sql, "100|archive")?;
    for database in ["postgres", profile.source(), profile.recovery_target()] {
        cluster.expect(
            database,
            "SELECT count(*) FROM pg_largeobject_metadata;",
            "0",
        )?;
    }
    Ok(())
}
