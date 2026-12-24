// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A consistent database dump and external original during a concurrent change.

use std::process::Command;

use crate::cluster::{Cluster, Profile};
use crate::session::Login;
use crate::{Trial, verified};

const VERIFY: &str = include_str!("../sql/verify-original.sql");
const LINKS: &str = "SELECT string_agg(inventory || '/' || object_id || '/' || storage_id,
                                       ',' ORDER BY inventory, object_id) FROM depot.original;";
const SHARED: &str = "1/1/100,1/2/100";

#[derive(Clone, Copy)]
enum Original {
    Archive(Profile),
    Replacement(Profile),
}

impl Original {
    fn script(self, sql: &str) -> String {
        let file = match self {
            Self::Archive(Profile::Provided) => "provided-100.bin",
            Self::Archive(Profile::Bundled) => "archive-100.bin",
            Self::Replacement(_) => "source-101.bin",
        };
        format!("\\set file_path /var/lib/postgresql/{file}\n{sql}")
    }

    fn verify(self, cluster: &Cluster) -> Trial {
        let (database, expected) = match self {
            Self::Archive(profile) => (
                profile.recovery_target(),
                "1|1|100|archive|t\n1|2|100|archive|t",
            ),
            Self::Replacement(profile) => (profile.source(), "1|1|101|replacement|t"),
        };
        let mut reader = cluster.login(database, Login::Migration)?;
        reader.write(&self.script(VERIFY))?;
        if reader.finish()? != expected {
            return Err(format!("unexpected original bytes, digest or links in {database}").into());
        }
        Ok(())
    }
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
         SELECT pg_export_snapshot();",
    )?;
    let snapshot = observer.row()?;
    observer.write(LINKS)?;
    if observer.row()? != SHARED {
        return Err("snapshot must include both links to the shared original".into());
    }
    change(cluster)?;
    cluster.expect(database, include_str!("../sql/replace-original.sql"), "")?;
    cluster.expect(database, LINKS, "1/1/101,1/2/100")?;
    cluster.expect(
        database,
        "DELETE FROM depot.original WHERE inventory = 1 AND object_id = 2 AND storage_id = 100
         RETURNING storage_id;",
        "100",
    )?;
    cluster.expect(database, LINKS, "1/1/101")?;
    observer.write(LINKS)?;
    if observer.row()? != SHARED {
        return Err("snapshot links changed during backup".into());
    }
    let copy = Original::Archive(profile).script(include_str!("../sql/archive-original.sql"));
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
    Original::Archive(profile).verify(cluster)?;
    Original::Replacement(profile).verify(cluster)?;
    for database in ["postgres", profile.source(), profile.recovery_target()] {
        cluster.expect(
            database,
            "SELECT count(*) FROM pg_largeobject_metadata;",
            "0",
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Original, VERIFY};
    use crate::cluster::Profile;

    #[test]
    fn recovery_imports_only_the_profile_archive() {
        for (profile, file) in [
            (Profile::Bundled, "archive-100.bin"),
            (Profile::Provided, "provided-100.bin"),
        ] {
            let sql = Original::Archive(profile).script(VERIFY);
            let imports: Vec<_> = sql
                .lines()
                .map(str::trim)
                .filter(|line| line.starts_with("\\lo_import"))
                .collect();
            assert_eq!(imports, ["\\lo_import :file_path"]);
            assert!(sql.starts_with(&format!("\\set file_path /var/lib/postgresql/{file}\n")));
            assert!(!sql.contains("source-"));
        }
    }
}
