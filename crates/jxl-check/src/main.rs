// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Networkless synthetic JPEG reconstruction experiment.

mod allocation;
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
        Request::Study(effort) => study(fixture::catalogue()?, effort, out),
        Request::Additional(effort) => study(fixture::additional()?, effort, out),
        Request::Previews => previews(out),
        Request::Retention => retention::run(out),
        Request::Allocation => allocation::run(out),
        Request::Original => Ok(out.write_all(&fixture::thumbnail()?)?),
        Request::Backup => {
            let (file, _) = codec::run("thumbnail", fixture::thumbnail()?, Effort::Nine)?;
            Ok(out.write_all(report::backup(&file)?)?)
        }
    }
}

fn previews(out: &mut impl Write) -> Trial {
    let inputs = fixture::catalogue()?;
    for (name, original) in inputs.into_iter().chain([("colour", fixture::colour())]) {
        let (file, _) = codec::run(name, original, Effort::Seven)?;
        if file.recovered != file.original {
            return Err("unverified preview input".into());
        }
        let length = u32::try_from(file.payload.len())?;
        out.write_all(&length.to_le_bytes())?;
        out.write_all(&file.payload)?;
    }
    Ok(())
}

fn study(inputs: Vec<(&'static str, Vec<u8>)>, effort: Effort, out: &mut impl Write) -> Trial {
    let mut files = Vec::new();
    for (name, original) in inputs {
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
