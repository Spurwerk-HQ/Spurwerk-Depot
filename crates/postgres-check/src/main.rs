// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Isolated PostgreSQL feasibility checks on a disposable Linux container.

mod claims;
mod cluster;
mod driver;
mod engine;
mod profiles;
mod scenarios;
mod session;
mod tls;
mod volume;

use std::env;
use std::error::Error;
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;
use std::process::Output;

use cluster::Cluster;
use driver::Driver;
use engine::Engine;

type Trial<T = ()> = Result<T, Box<dyn Error>>;

enum Check {
    Profiles,
    Driver(Driver),
    Tls,
}

impl Check {
    fn parse(mut args: impl Iterator<Item = OsString>) -> Trial<Self> {
        match (args.next(), args.next(), args.next()) {
            (None, None, None) => Ok(Self::Profiles),
            (Some(mode), None, None) if mode == "--tls" => Ok(Self::Tls),
            (Some(mode), Some(file), None) if mode == "--driver" => {
                Driver::from_path(Path::new(&file)).map(Self::Driver)
            }
            _ => Err("expected no arguments, --tls or --driver <test> after the engine".into()),
        }
    }

    fn run(&self, cluster: &Cluster) -> Trial<&'static str> {
        match self {
            Self::Profiles => {
                scenarios::run(cluster)?;
                Ok("Disposable PostgreSQL checks passed.")
            }
            Self::Driver(_) => {
                Driver::run(cluster)?;
                Ok("Rust driver and independent psql balance passed.")
            }
            Self::Tls => {
                profiles::run(cluster)?;
                tls::run(cluster)?;
                Ok("PostgreSQL TLS 1.3 and X25519 passed for both profiles, logins and rotation.")
            }
        }
    }
}

fn main() -> Trial {
    let mut args = env::args_os().skip(1);
    let engine = Engine::parse(args.by_ref().take(1))?;
    let check = Check::parse(args)?;
    let mount = match &check {
        Check::Driver(driver) => Some(driver),
        Check::Profiles | Check::Tls => None,
    };
    let cluster = Cluster::start(engine, mount)?;
    let result = cluster.initialise().and_then(|()| check.run(&cluster));
    let cleanup = cluster.stop();
    match (result, cleanup) {
        (Ok(message), Ok(())) => writeln!(io::stdout(), "{message}").map_err(Into::into),
        (Err(first), Err(second)) => Err(format!("{first}. Cleanup failed: {second}").into()),
        (Err(error), Ok(())) | (Ok(_), Err(error)) => Err(error),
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

#[cfg(test)]
mod tests {
    use super::Check;

    #[test]
    fn only_a_single_tls_flag_can_enable_container_loopback() {
        assert!(matches!(
            Check::parse(std::iter::empty()),
            Ok(Check::Profiles)
        ));
        assert!(matches!(
            Check::parse(["--tls".into()].into_iter()),
            Ok(Check::Tls)
        ));
        for flags in [
            "--tls --driver file",
            "--tls --tls",
            "--tls 127.0.0.1",
            "--driver",
            "--driver missing",
            "--test file",
            "--driver missing extra",
        ] {
            assert!(Check::parse(flags.split_whitespace().map(Into::into)).is_err());
        }
    }
}
