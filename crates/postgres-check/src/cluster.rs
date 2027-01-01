// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Disposable PostgreSQL cluster with socket-only initialisation.

use std::process::{Command, Output};

use super::driver::Driver;
use super::engine::Engine;
use super::instance::Instance;
use super::isolation::{self, DriverMount, Phase};
use super::output::Step;
use super::{Trial, removal, roles};

pub(super) const SERVER_LOG: &str = "/var/lib/postgresql/log";
const SOCKET: &str = "/var/run/postgresql";

/// Installation profile whose snapshot is under test.
#[derive(Clone, Copy)]
pub(super) enum Profile {
    Provided,
    Bundled,
}

impl Profile {
    /// Returns the live database for this profile.
    pub(super) const fn source(self) -> &'static str {
        match self {
            Self::Provided => "provided",
            Self::Bundled => "inventory",
        }
    }

    /// Returns the non-login role found only in this profile's rollback archive.
    pub(super) const fn retired_recipient(self) -> &'static str {
        match self {
            Self::Provided => "depot_retired",
            Self::Bundled => "bundled_retired",
        }
    }

    /// Returns the empty database allocated to this recovery trial.
    pub(super) const fn recovery_target(self) -> &'static str {
        match self {
            Self::Provided => "provided_recovery",
            Self::Bundled => "restored",
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum ServerAction {
    Start,
    Restart,
    RestartTls,
}

#[derive(Clone, Copy, Debug)]
enum ContainerAction {
    Start,
    Stop,
    Discard,
}

impl ContainerAction {
    const fn arguments(self) -> &'static [&'static str] {
        match self {
            Self::Start => &["start"],
            Self::Stop => &["stop", "--timeout", "3"],
            Self::Discard => &["rm", "--force"],
        }
    }
}

pub(super) struct Cluster {
    engine: Engine,
    id: String,
    driver: DriverMount,
    pub(super) instance: Instance,
}

impl Cluster {
    pub(super) fn start(engine: Engine, driver: Option<&Driver>) -> Trial<Self> {
        engine.check_host()?;
        let created = engine.create(driver)?.output()?;
        let id = Step::ContainerCreation.verified(&created)?.to_owned();
        if id.len() != 64
            || !id
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        {
            return Err("expected a full container ID".into());
        }
        let driver = match driver {
            Some(_) => DriverMount::ReadOnly,
            None => DriverMount::Absent,
        };
        let cluster = Self {
            engine,
            id,
            driver,
            instance: Instance::Source,
        };
        let activation = isolation::check(engine, &cluster.id, driver, Phase::Created)
            .and_then(|()| cluster.transition(ContainerAction::Start));
        if let Err(error) = activation {
            return crate::with_cleanup(Err(error), cluster.transition(ContainerAction::Discard));
        }
        Ok(cluster)
    }

    fn transition(&self, action: ContainerAction) -> Trial {
        let apply = || {
            let status = self
                .engine
                .command()
                .args(action.arguments())
                .arg(&self.id)
                .output()?
                .status;
            if !status.success() {
                return Err(
                    format!("database container action {action:?} failed: {status}").into(),
                );
            }
            Ok(())
        };
        match action {
            ContainerAction::Start => apply(),
            ContainerAction::Stop | ContainerAction::Discard => {
                removal::confirm(self.engine, &self.id, apply)
            }
        }
    }

    pub(super) fn stop(self) -> Trial {
        self.transition(ContainerAction::Stop)
    }

    pub(super) fn command(&self, name: &str) -> Command {
        let mut command = self.engine.command();
        command.args(["exec", "-i", &self.id, name]);
        command
    }

    pub(super) fn run_driver(&self, program: &str, test: &str) -> Trial<Vec<u8>> {
        let output = self
            .engine
            .command()
            .args([
                "exec",
                "--env=SPWK_I0_DISPOSABLE_DRIVER=1",
                &self.id,
                program,
                "--ignored",
                "--exact",
                test,
                "--test-threads=1",
                "--no-capture",
            ])
            .output()?;
        if !output.status.success() {
            return Err(format!("driver test {test} failed with {}", output.status).into());
        }
        Ok(output.stdout)
    }

    fn restore_command(&self, database: &str, archive: &str) -> Command {
        let mut command = self.command("pg_restore");
        command.args([
            "--username=depot_owner",
            "--no-password",
            "--no-owner",
            "--exit-on-error",
            "--single-transaction",
            "--dbname",
            database,
            archive,
        ]);
        command
    }

    /// Runs `pg_restore` as the migration role and returns its status for the scenario to check.
    ///
    /// # Errors
    /// Fails if the process cannot run or the temporary grant cannot be checked or removed.
    pub(super) fn restore(&self, profile: Profile, archive: &str) -> Trial<Output> {
        let database = profile.recovery_target();
        roles::require_closed(self, database)?;
        let result = self
            .expect(
                database,
                &format!("GRANT CREATE ON DATABASE {database} TO depot_owner;"),
                "",
            )
            .and_then(|()| roles::restoring(self, database))
            .and_then(|()| {
                self.restore_command(database, archive)
                    .output()
                    .map_err(Into::into)
            });
        let cleanup = self
            .expect(
                database,
                &format!("REVOKE CREATE ON DATABASE {database} FROM depot_owner;"),
                "",
            )
            .and_then(|()| roles::require_closed(self, database));
        match (result, cleanup) {
            (Ok(output), Ok(())) => Ok(output),
            (Err(error), Err(cleanup)) => {
                Err(format!("{error}. Grant cleanup failed: {cleanup}").into())
            }
            (Err(error), Ok(())) | (Ok(_), Err(error)) => Err(error),
        }
    }

    /// Stops the source server before reusing its local socket for the recovery cluster.
    ///
    /// # Errors
    /// Fails if the source cannot be stopped or a fresh data directory cannot be initialised.
    pub(super) fn rebuild(&mut self) -> Trial {
        if self.instance != Instance::Source || !matches!(self.driver, DriverMount::Absent) {
            return Err("expected the socket-only stock trial".into());
        }
        Step::ServerControl.verified(
            &self
                .command("pg_ctl")
                .args(["-D", self.instance.directory(), "-w", "-t", "20", "stop"])
                .output()?,
        )?;
        self.instance = Instance::Recovery;
        self.initialise()
    }

    pub(super) fn initialise(&self) -> Trial {
        isolation::check(self.engine, &self.id, self.driver, Phase::Running)?;
        Step::Initialise.verified(
            &self
                .command("initdb")
                .args(self.instance.init_options())
                .output()?,
        )?;
        self.control(ServerAction::Start)?;
        self.expect("postgres", "SHOW listen_addresses;", "")?;
        self.expect("postgres", "SHOW server_version_num;", "190000")
    }

    pub(super) fn control(&self, action: ServerAction) -> Trial {
        let (verb, address) = match action {
            ServerAction::Start => ("start", "''"),
            ServerAction::Restart => ("restart", "''"),
            ServerAction::RestartTls => ("restart", "127.0.0.1"),
        };
        let options = format!(
            "-h {address} -k {SOCKET} -c statement_timeout=15000 \
             -c idle_in_transaction_session_timeout=30000 \
             -c log_min_error_statement=panic -c log_error_verbosity=terse \
             -c log_parameter_max_length=0 -c log_parameter_max_length_on_error=0"
        );
        Step::ServerControl.verified(
            &self
                .command("pg_ctl")
                .args([
                    "-D",
                    self.instance.directory(),
                    "-l",
                    SERVER_LOG,
                    "-o",
                    &options,
                    "-w",
                    "-t",
                    "20",
                    verb,
                ])
                .output()?,
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use super::{Cluster, Engine, Profile};
    use crate::isolation::DriverMount;
    use crate::snapshot;

    fn cluster() -> Cluster {
        Cluster {
            engine: Engine::Docker,
            id: "synthetic".into(),
            driver: DriverMount::Absent,
            instance: super::Instance::Source,
        }
    }

    #[test]
    fn both_dumps_use_the_owner_and_only_the_provided_database_filters_schemas() {
        let cluster = cluster();
        for (profile, database, filter) in [
            (Profile::Provided, "provided", Some("--schema=depot")),
            (Profile::Bundled, "inventory", None),
        ] {
            let command = snapshot::dump(&cluster, profile, "/fixture.dump");
            let mut args = command.get_args().skip_while(|arg| *arg != "pg_dump");
            assert_eq!(args.next(), Some(OsStr::new("pg_dump")));
            let mut expected = vec!["--username=depot_owner", "--no-password", "--format=custom"];
            expected.extend(filter);
            expected.extend(["--file", "/fixture.dump", "--dbname", database]);
            assert!(
                args.eq(expected),
                "unexpected dump arguments for {database}"
            );
        }
    }

    #[test]
    fn restores_as_the_migration_login_without_reassigning_owners_or_prompting() {
        let cluster = cluster();
        let command = cluster.restore_command("provided_recovery", "/fixture.dump");
        let args: Vec<_> = command.get_args().collect();
        let position = args
            .iter()
            .position(|&arg| arg == "pg_restore")
            .expect("restore");
        assert_eq!(
            &args[position + 1..],
            [
                "--username=depot_owner",
                "--no-password",
                "--no-owner",
                "--exit-on-error",
                "--single-transaction",
                "--dbname",
                "provided_recovery",
                "/fixture.dump"
            ]
        );
    }
}
