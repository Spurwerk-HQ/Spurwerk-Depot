// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Offline CMS feasibility checks with two disposable ML-DSA identities.

mod inventory;
mod open_ssl;
mod scenarios;

use std::env;
use std::error::Error;
use std::io;
use std::path::Path;

use open_ssl::OpenSsl;

type Trial<T = ()> = Result<T, Box<dyn Error>>;

fn main() -> Trial {
    use std::io::Write;

    let mut args = env::args_os().skip(1);
    let (Some(root), None) = (args.next(), args.next()) else {
        return Err("usage: spwk-depot-signature-check <absolute staging directory>".into());
    };
    let tool = OpenSsl::prepare(Path::new(&root))?;
    let result = scenarios::run(&tool);
    match (result, tool.clean_up()) {
        (Ok(()), Ok(())) => {
            writeln!(io::stdout(), "Synthetic CMS signature checks passed.")?;
            Ok(())
        }
        (Err(first), Err(second)) => Err(format!("{first}. Cleanup failed: {second}").into()),
        (Err(error), Ok(())) | (Ok(()), Err(error)) => Err(error),
    }
}
