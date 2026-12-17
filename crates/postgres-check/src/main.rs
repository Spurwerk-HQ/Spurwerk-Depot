// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Isolated PostgreSQL feasibility checks on a disposable Linux container.

mod claims;
mod cluster;
mod profiles;
mod scenarios;
mod session;
mod volume;

use std::env;
use std::error::Error;
use std::io::{self, Write};

use cluster::Cluster;

type Trial<T = ()> = Result<T, Box<dyn Error>>;

fn main() -> Trial {
    if env::args_os().skip(1).ne([std::ffi::OsStr::new("docker")]) {
        return Err("usage: spwk-depot-postgres-check docker".into());
    }
    let cluster = Cluster::start()?;
    let result = scenarios::run(&cluster);
    let cleanup = cluster.stop();
    match (result, cleanup) {
        (Ok(()), Ok(())) => {
            writeln!(io::stdout(), "Disposable PostgreSQL checks passed.").map_err(Into::into)
        }
        (Err(first), Err(second)) => Err(format!("{first}. Cleanup failed: {second}").into()),
        (Err(error), Ok(())) | (Ok(()), Err(error)) => Err(error),
    }
}
