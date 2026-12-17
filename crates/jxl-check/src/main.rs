// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Networkless synthetic JPEG reconstruction experiment.

mod codec;
mod fixture;
mod measure;
mod report;
mod request;
mod retention;
#[cfg(test)]
mod tests;

use std::env;
use std::error::Error;
use std::ffi::OsString;
use std::io::{self, Write};

use codec::Effort;
use request::Request;

type Trial<T = ()> = Result<T, Box<dyn Error>>;

fn main() -> Trial {
    let mut out = io::stdout().lock();
    run(env::args_os().skip(1), &mut out)?;
    out.flush()?;
    Ok(())
}

fn run(args: impl Iterator<Item = OsString>, out: &mut impl Write) -> Trial {
    match Request::parse(args)? {
        Request::Study(effort) => study(effort, out),
        Request::Retention => retention::run(out),
        Request::Original => Ok(out.write_all(&fixture::thumbnail()?)?),
        Request::Backup => {
            let (file, _) = codec::run("thumbnail", fixture::thumbnail()?, Effort::Nine)?;
            Ok(out.write_all(report::backup(&file)?)?)
        }
    }
}

fn study(effort: Effort, out: &mut impl Write) -> Trial {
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
    report::write(out, &report)?;
    measure::write(out)?;
    if files.iter().any(|file| file.original != file.recovered) {
        return Err("at least one JPEG could not be reconstructed exactly".into());
    }
    Ok(())
}
