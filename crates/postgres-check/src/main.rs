// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Isolated PostgreSQL feasibility checks on a disposable Linux container.

mod claims;
mod cluster;
mod engine;
mod profiles;
mod scenarios;
mod session;
mod volume;

use std::env;
use std::error::Error;
use std::io::{self, Write};
use std::process::Output;

use cluster::Cluster;
use engine::Engine;

type Trial<T = ()> = Result<T, Box<dyn Error>>;

fn main() -> Trial {
    let engine = Engine::parse(env::args_os().skip(1))?;
    let cluster = Cluster::start(engine)?;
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

fn verified(output: Output) -> Trial<String> {
    if !output.status.success() {
        return Err(format!(
            "{}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}
