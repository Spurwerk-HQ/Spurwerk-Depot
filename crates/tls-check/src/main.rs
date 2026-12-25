// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Synthetic TLS 1.3 checks using the isolated OpenSSL CLI on IPv4 loopback.

mod fixture;
mod observation;
mod pin;
mod process;
mod scenarios;

use std::env;
use std::error::Error;
use std::io;
use std::path::Path;

use fixture::Fixture;

type Trial<T = ()> = Result<T, Box<dyn Error>>;

fn main() -> Trial {
    use std::io::Write;

    let mut args = env::args_os().skip(1);
    let (Some(package), Some(scratch), None) = (args.next(), args.next(), args.next()) else {
        return Err("usage: spwk-depot-tls-check <verified staging root> <work directory>".into());
    };
    let fixture = Fixture::prepare(Path::new(&package), Path::new(&scratch))?;
    let result = scenarios::run(&fixture);
    process::finish(result, fixture.clean_up())?;
    writeln!(io::stdout(), "Synthetic TLS checks passed.")?;
    Ok(())
}
