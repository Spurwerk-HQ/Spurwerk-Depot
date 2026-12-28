// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A consistent database dump and external original during a concurrent change.

use std::process::Command;

use crate::Trial;
use crate::cluster::{Cluster, Profile};
use crate::instance::Instance;
use crate::output::{Step, require_missing_recipient};
use crate::session::{Login, Session};

const VERIFY: &str = include_str!("../sql/verify-original.sql");
const STOCK: &str = include_str!("../sql/restored-stock.sql");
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
        let profile = match self {
            Self::Archive(profile) | Self::Replacement(profile) => profile,
        };
        let file = match self {
            Self::Archive(Profile::Provided) => "provided-100.bin",
            Self::Archive(Profile::Bundled) => "archive-100.bin",
            Self::Replacement(Profile::Provided) => "provided-source-101.bin",
            Self::Replacement(Profile::Bundled) => "source-101.bin",
        };
        let (initial, replacement) = match profile {
            Profile::Bundled => ("494f000a0dff11", "494f000a0dff12"),
            Profile::Provided => ("494f000a0dff21", "494f000a0dff22"),
        };
        format!(
            "\\set file_path /var/lib/postgresql/{file}\n\
             \\set initial_hex {initial}\n\
             \\set replacement_hex {replacement}\n{sql}"
        )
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
            return Err("unexpected original bytes, digest or links".into());
        }
        Ok(())
    }
}

fn source_script(profile: Profile, sql: &str) -> String {
    let source = profile.source();
    format!("\\set source_path /var/lib/postgresql/{source}-source-100.bin\n{sql}")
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

fn stale_archive(profile: Profile) -> &'static str {
    match profile {
        Profile::Provided => "/var/lib/postgresql/stale-grant.dump",
        Profile::Bundled => "/var/lib/postgresql/bundled-stale-grant.dump",
    }
}

fn capture_stale_grant(cluster: &Cluster, profile: Profile) -> Trial {
    let recipient = profile.retired_recipient();
    cluster.expect(
        profile.source(),
        &format!(
            "CREATE ROLE {recipient} NOLOGIN;
         GRANT SELECT ON depot.lot TO {recipient};"
        ),
        "",
    )?;
    Step::Dump.verified(&dump(cluster, profile, stale_archive(profile)).output()?)?;
    cluster.expect(
        profile.source(),
        &format!(
            "REVOKE SELECT ON depot.lot FROM {recipient};
         DROP ROLE {recipient};"
        ),
        "",
    )
}

/// Requires a missing recipient to roll back the entire restore.
///
/// # Errors
/// Fails on an unexpected diagnostic, residual schema or changed privileges.
pub(super) fn check_rollback(cluster: &Cluster, profile: Profile) -> Trial {
    const EMPTY: &str = "SELECT to_regnamespace('depot') IS NULL;";
    let target = profile.recovery_target();
    cluster.expect(target, EMPTY, "t")?;
    crate::diagnostics::check(cluster, profile, || {
        let failed = cluster.restore(profile, stale_archive(profile))?;
        require_missing_recipient(&failed, profile)
    })?;
    cluster.expect(target, EMPTY, "t")
}

/// Captures a rollback control and a consistent dump across the change and file copy.
///
/// # Errors
/// Returns an error if the original changes in the snapshot or any operation fails.
pub(super) fn capture(
    cluster: &Cluster,
    profile: Profile,
    path: &str,
    change: impl FnOnce(&Cluster) -> Trial,
) -> Trial {
    let stage = Original::Replacement(profile).script(include_str!("../sql/stage-originals.sql"));
    cluster.expect("postgres", &source_script(profile, &stage), "")?;
    capture_stale_grant(cluster, profile)?;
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
    cluster.expect("postgres", &source_script(profile, &copy), "")?;
    Step::Dump.verified(
        &dump(cluster, profile, path)
            .args(["--snapshot", &snapshot])
            .output()?,
    )?;
    observer.write("COMMIT;")?;
    observer.finish()?;
    Ok(())
}

/// Requires each independent change to invalidate the restored stock before admission.
///
/// # Errors
/// Fails if a changed snapshot passes or the transaction cannot be rolled back.
pub(super) fn check_stock_controls(cluster: &Cluster, profile: Profile) -> Trial {
    let mut migration = cluster.login(profile.recovery_target(), Login::Migration)?;
    migration.write("BEGIN; SAVEPOINT baseline;")?;
    for change in [
        "INSERT INTO depot.permission SELECT inventory, 2 FROM depot.movement;",
        "DELETE FROM depot.permission;",
        "UPDATE depot.lot SET owned = owned + 1 WHERE reserved = 1;",
        "UPDATE depot.movement SET slot = 3;",
        "UPDATE depot.movement SET member = 2;",
        "DELETE FROM depot.event;",
    ] {
        migration.write(change)?;
        migration.write(STOCK)?;
        if migration.row()? != "f" {
            return Err("changed stock snapshot accepted".into());
        }
        migration.write("ROLLBACK TO SAVEPOINT baseline;")?;
    }
    migration.write("ROLLBACK;")?;
    verify_stock(migration)
}

fn verify_stock(mut migration: Session) -> Trial {
    migration.write(STOCK)?;
    if migration.finish()? != "t" {
        return Err("restored stock or permissions differ from the snapshot".into());
    }
    Ok(())
}

/// Checks stock, references and file contents without retaining large objects.
///
/// # Errors
/// Returns an error on missing, stale or inconsistent data.
pub(super) fn verify(cluster: &Cluster, profile: Profile) -> Trial {
    verify_stock(cluster.login(profile.recovery_target(), Login::Migration)?)?;
    Original::Archive(profile).verify(cluster)?;
    let no_objects = |database| {
        cluster.expect(
            database,
            "SELECT count(*) FROM pg_largeobject_metadata;",
            "0",
        )
    };
    if cluster.instance == Instance::Source {
        Original::Replacement(profile).verify(cluster)?;
        no_objects(profile.source())?;
    }
    no_objects("postgres")?;
    no_objects(profile.recovery_target())
}

#[cfg(test)]
mod tests {
    use super::{Original, VERIFY};
    use crate::cluster::Profile;

    #[test]
    fn profile_samples_differ_even_with_the_same_storage_numbers() {
        fn setting<'a>(script: &'a str, prefix: &str) -> &'a str {
            script
                .lines()
                .find_map(|line| line.strip_prefix(prefix))
                .expect("missing psql fixture setting")
        }

        for original in [Original::Archive, Original::Replacement] {
            let bundled = original(Profile::Bundled).script(VERIFY);
            let provided = original(Profile::Provided).script(VERIFY);
            for prefix in [
                "\\set file_path ",
                "\\set initial_hex ",
                "\\set replacement_hex ",
            ] {
                assert_ne!(
                    setting(&bundled, prefix),
                    setting(&provided, prefix),
                    "shared profile input for {prefix}"
                );
            }
        }
    }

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
