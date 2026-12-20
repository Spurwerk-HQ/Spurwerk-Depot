// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Disposable PostgreSQL cluster with socket-only initialisation.

use std::process::Command;

use super::driver::Driver;
use super::engine::Engine;
use super::isolation::{self, DriverMount};
use super::{Trial, verified};

const DATA: &str = "/var/lib/postgresql/depot";
const SOCKET: &str = "/var/run/postgresql";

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

    /// Restores an archive into the existing disposable target in one transaction.
    ///
    /// # Errors
    /// Returns an error if the restore process fails.
    pub(super) fn restore(&self, database: &str, archive: &str) -> Trial {
        verified(
            self.command("pg_restore")
                .args([
                    "--exit-on-error",
                    "--single-transaction",
                    "--dbname",
                    database,
                    archive,
                ])
                .output()?,
        )?;
        Ok(())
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
