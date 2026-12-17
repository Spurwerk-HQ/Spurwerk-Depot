// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A single Cargo-built test executable for a fresh peer-only cluster.

#[cfg(test)]
mod tests;

use std::ffi::OsString;
use std::fs;
use std::path::Path;

use crate::Trial;
use crate::cluster::Cluster;

const PROGRAM: &str = "/depot-driver";
const CASE: &str = "trial::peer_transactions";
const BALANCE: &str = "SELECT quantity, (SELECT count(*) FROM depot.movement),
    (SELECT sum(quantity) FROM depot.movement),
    (SELECT string_agg(operation::text, ',' ORDER BY operation) FROM depot.movement)
    FROM depot.lot WHERE article=1;";

pub(super) struct Driver(String);

impl Driver {
    pub(super) fn parse(mut args: impl Iterator<Item = OsString>) -> Trial<Option<Self>> {
        match (args.next(), args.next(), args.next()) {
            (None, None, None) => Ok(None),
            (Some(mode), Some(file), None) if mode == "--driver" => {
                Self::from_path(Path::new(&file)).map(Some)
            }
            _ => Err("expected --driver followed by the Cargo test executable".into()),
        }
    }

    fn from_path(file: &Path) -> Trial<Self> {
        let path = file.to_str().ok_or("expected a UTF-8 test path")?;
        if !file.is_absolute() || path.contains([',', '"']) || path.chars().any(char::is_control) {
            return Err("invalid driver mount source".into());
        }
        let name = file
            .file_name()
            .and_then(|part| part.to_str())
            .ok_or("missing file name")?;
        validate_name(name)?;
        if !fs::symlink_metadata(file)?.is_file() {
            return Err("the driver must be a regular file".into());
        }
        Ok(Self(path.to_owned()))
    }

    pub(super) fn mount(&self) -> String {
        format!("type=bind,source={},target={PROGRAM},ro", self.0)
    }

    pub(super) fn run(cluster: &Cluster) -> Trial {
        cluster
            .run_driver(PROGRAM, CASE)
            .and_then(|log| check_output(&log))?;
        cluster.expect("postgres", BALANCE, "5|2|7|1,2")
    }
}

fn validate_name(name: &str) -> Trial {
    const CARGO_HASH_LENGTH: usize = 16;
    if name
        .strip_prefix("depot_i0_driver_review-")
        .is_some_and(|suffix| {
            suffix.len() == CARGO_HASH_LENGTH && suffix.bytes().all(|b| b.is_ascii_hexdigit())
        })
    {
        return Ok(());
    }
    Err("unexpected Cargo test executable".into())
}

fn check_output(output: &str) -> Trial {
    let success = format!("test {CASE} ... ok");
    if output.lines().any(|line| line == "running 1 test")
        && output.lines().any(|line| line == success)
    {
        return Ok(());
    }
    Err("expected exactly one successful peer transaction test".into())
}
