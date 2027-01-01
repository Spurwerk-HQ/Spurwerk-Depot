// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Select the read-only Cargo test executable and verify independent database results.

#[cfg(test)]
mod tests;

use std::env;
use std::fs;
use std::path::Path;

use crate::Trial;
use crate::cluster::{Cluster, Profile};

pub(super) const PROGRAM: &str = "/depot-driver";
const BALANCE: &str = "SELECT quantity, (SELECT count(*) FROM depot.movement),
    (SELECT sum(quantity) FROM depot.movement),
    (SELECT string_agg(operation::text, ',' ORDER BY operation) FROM depot.movement)
    FROM depot.lot WHERE article=1;";

pub(super) struct Driver(String);

#[derive(Clone, Copy)]
pub(super) enum Harness {
    Peer,
    Inventory,
    Tls,
}

impl Harness {
    fn validate_name(self, name: &str) -> Trial {
        const CARGO_HASH_LENGTH: usize = 16;
        let prefix = match self {
            Self::Peer | Self::Inventory => "depot_i0_driver_review-",
            Self::Tls => "depot_i0_tls_driver_review-",
        };
        if name.strip_prefix(prefix).is_some_and(|suffix| {
            suffix.len() == CARGO_HASH_LENGTH && suffix.bytes().all(|b| b.is_ascii_hexdigit())
        }) {
            return Ok(());
        }
        Err("unexpected Cargo test executable".into())
    }

    pub(super) fn driver(self, file: &Path) -> Trial<Driver> {
        if let Self::Tls | Self::Inventory = self {
            require_hosted_runner()?;
        }
        let path = file.to_str().ok_or("expected a UTF-8 test path")?;
        if !file.is_absolute() || path.contains([',', '"']) || path.chars().any(char::is_control) {
            return Err("invalid driver mount source".into());
        }
        let name = file
            .file_name()
            .and_then(|part| part.to_str())
            .ok_or("missing file name")?;
        self.validate_name(name)?;
        if !fs::symlink_metadata(file)?.is_file() {
            return Err("the driver must be a regular file".into());
        }
        Ok(Driver(path.to_owned()))
    }
}

impl Driver {
    pub(super) fn mount(&self) -> String {
        format!("type=bind,source={},target={PROGRAM},ro", self.0)
    }
}

pub(super) fn peer_transactions(cluster: &Cluster) -> Trial {
    Case::PeerTransactions.run(cluster)?;
    cluster.expect("postgres", BALANCE, "5|2|7|1,2")?;
    cluster.expect("postgres", "CREATE DATABASE inventory;", "")?;
    let mut setup = cluster.session("inventory")?;
    setup.write("CREATE SCHEMA depot;")?;
    setup.write(include_str!("../sql/001-stock.sql"))?;
    setup.write(include_str!("../sql/002-pairing.sql"))?;
    setup.write(crate::INVENTORY_SEED)?;
    setup.finish()?;
    Case::LostReply.run(cluster)?;
    check_committed_stock(cluster)
}

pub(super) fn check_committed_stock(cluster: &Cluster) -> Trial {
    cluster.expect(
        "inventory",
        "SELECT reserved, revision, (SELECT count(*) FROM depot.movement),
                (SELECT count(*) FROM depot.event)
         FROM depot.lot WHERE inventory = 1 AND article = 2;",
        "4|1|1|1",
    )
}

fn require_hosted_runner() -> Trial {
    if cfg!(target_os = "linux")
        && approved_runner(
            env::consts::ARCH,
            &env::var("GITHUB_ACTIONS")?,
            &env::var("RUNNER_ENVIRONMENT")?,
            &env::var("RUNNER_OS")?,
            &env::var("RUNNER_ARCH")?,
        )
    {
        return Ok(());
    }
    Err("this driver requires a native GitHub-hosted Linux runner".into())
}

fn approved_runner(
    arch: &str,
    actions: &str,
    environment: &str,
    runner_os: &str,
    runner_arch: &str,
) -> bool {
    actions == "true"
        && environment == "github-hosted"
        && runner_os == "Linux"
        && matches!(
            (arch, runner_arch),
            ("x86_64", "X64") | ("aarch64", "ARM64")
        )
}

#[derive(Clone, Copy)]
pub(super) enum Case {
    PeerTransactions,
    LostReply,
    InventoryReadback(Profile),
    Initial,
    TlsLostReply,
    Expired,
    Renewed,
}

impl Case {
    fn name(self) -> &'static str {
        match self {
            Self::PeerTransactions => "trial::peer_transactions",
            Self::LostReply => "trial::lost_reply",
            Self::InventoryReadback(Profile::Bundled) => "trial::readback::bundled_lots",
            Self::InventoryReadback(Profile::Provided) => "trial::readback::provided_lots",
            Self::Initial => "trial::initial",
            Self::TlsLostReply => "trial::tls_lost_reply",
            Self::Expired => "trial::expired",
            Self::Renewed => "trial::renewed",
        }
    }

    pub(super) fn run(self, cluster: &Cluster) -> Trial {
        let output = cluster.run_driver(PROGRAM, self.name())?;
        self.check_output(std::str::from_utf8(&output)?)
    }

    fn check_output(self, output: &str) -> Trial {
        let name = self.name();
        let success = format!("test {name} ... ok");
        let mut lines = output.lines().filter(|line| !line.is_empty());
        if lines.next() == Some("running 1 test")
            && lines.next() == Some(success.as_str())
            && lines.next().is_some_and(successful_summary)
            && lines.next().is_none()
        {
            return Ok(());
        }
        Err(format!("expected exactly one successful {name} test").into())
    }
}

fn successful_summary(line: &str) -> bool {
    const OUTCOME: &str = "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; ";
    let Some((filtered, elapsed)) = line
        .strip_prefix(OUTCOME)
        .and_then(|tail| tail.strip_suffix('s'))
        .and_then(|tail| tail.split_once(" filtered out; finished in "))
    else {
        return false;
    };
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|byte| byte.is_ascii_digit());
    digits(filtered)
        && elapsed
            .split_once('.')
            .is_some_and(|(seconds, fraction)| digits(seconds) && digits(fraction))
}
