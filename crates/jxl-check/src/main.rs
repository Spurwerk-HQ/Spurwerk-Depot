// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Networkless synthetic JPEG reconstruction experiment.

mod codec;
mod fixture;
mod measure;
mod report;
#[cfg(test)]
mod tests;

use std::env;
use std::error::Error;
use std::io::{self, Write};

use codec::Effort;

type Trial<T = ()> = Result<T, Box<dyn Error>>;

fn main() -> Trial {
    let effort = Effort::parse(env::args_os().skip(1))?;
    let mut out = io::stdout().lock();
    let mut files = Vec::new();
    for (name, original) in fixture::catalogue()? {
        let (file, observations) = codec::run(name, original, effort)?;
        writeln!(
            out,
            "{} original={} payload={} exact={} import_us={} retrieval_us={} staging_bytes={}",
            file.name,
            file.original.len(),
            file.payload.len(),
            file.original == file.recovered,
            observations.import.as_micros(),
            observations.retrieval.as_micros(),
            observations.staging_bytes,
        )?;
        files.push(file);
    }
    let report = report::summarise(&files)?;
    report::write(&mut out, &report)?;
    measure::write(&mut out)?;
    out.flush()?;
    if files.iter().any(|file| file.original != file.recovered) {
        return Err("at least one JPEG could not be reconstructed exactly".into());
    }
    Ok(())
}
