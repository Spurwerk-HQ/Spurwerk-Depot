// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Disposable PostgreSQL cluster with socket-only initialisation.

use std::process::{Command, Output};

use super::driver::Driver;
use super::engine::Engine;
use super::isolation::{self, DriverMount};
use super::{Trial, verified};

const DATA: &str = "/var/lib/postgresql/depot";
const SOCKET: &str = "/var/run/postgresql";

/// Installation profile whose snapshot is under test.
#[derive(Clone, Copy)]
pub(super) enum Profile {
    Provided,
    Bundled,
}

impl Profile {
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

pub(super) struct Cluster {
    engine: Engine,
    id: String,
    driver: DriverMount,
}

impl Cluster {
    pub(super) fn start(engine: Engine, driver: Option<&Driver>) -> Trial<Self> {
        engine.check_host()?;
        let id = verified(engine.launch(driver)?.output()?)?;
        if id.len() != 64 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("expected a full container ID".into());
        }
        let driver = match driver {
            Some(_) => DriverMount::ReadOnly,
            None => DriverMount::Absent,
        };
        Ok(Self { engine, id, driver })
    }

    pub(super) fn stop(self) -> Trial {
        verified(
            self.engine
                .command()
                .args(["stop", "--timeout", "3", &self.id])
                .output()?,
        )?;
        Ok(())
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
        const RIGHTS: &str =
            "SELECT has_database_privilege('depot_owner', current_database(), 'CREATE'),
                    has_database_privilege('depot_runtime', current_database(), 'CREATE');";
        let database = profile.recovery_target();
        self.expect(database, RIGHTS, "f|f")?;
        self.expect(
            database,
            &format!("GRANT CREATE ON DATABASE {database} TO depot_owner;"),
            "",
        )?;
        let result = self.restore_command(database, archive).output();
        self.expect(
            database,
            &format!("REVOKE CREATE ON DATABASE {database} FROM depot_owner;"),
            "",
        )?;
        self.expect(database, RIGHTS, "f|f")?;
        Ok(result?)
    }

    pub(super) fn initialise(&self) -> Trial {
        isolation::check(self.engine, &self.id, self.driver)?;
        verified(
            self.command("initdb")
                .args(["-D", DATA, "--auth-local=peer", "--auth-host=reject"])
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
             -c idle_in_transaction_session_timeout=30000"
        );
        verified(
            self.command("pg_ctl")
                .args([
                    "-D",
                    DATA,
                    "-l",
                    "/var/lib/postgresql/log",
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
    use super::{Cluster, Engine};
    use crate::isolation::DriverMount;

    #[test]
    fn restores_as_the_migration_login_without_reassigning_owners_or_prompting() {
        let cluster = Cluster {
            engine: Engine::Docker,
            id: "synthetic".into(),
            driver: DriverMount::Absent,
        };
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
