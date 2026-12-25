// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Serial codec invocations on fixed inputs in the ephemeral worker.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Output};
use std::time::{Duration, Instant};

use crate::Trial;
use crate::measure;

const RESTORED: &str = "recovered.jpg";

#[derive(Clone, Copy)]
pub(super) enum Effort {
    Five,
    Seven,
    Nine,
}

impl Effort {
    fn option(self) -> &'static str {
        match self {
            Self::Five => "--effort=5",
            Self::Seven => "--effort=7",
            Self::Nine => "--effort=9",
        }
    }
}

pub(super) struct Files {
    pub(super) name: &'static str,
    pub(super) original: Vec<u8>,
    pub(super) payload: Vec<u8>,
    pub(super) recovered: Vec<u8>,
}

impl Files {
    pub(super) fn new(
        name: &'static str,
        original: Vec<u8>,
        payload: Vec<u8>,
        recovered: Vec<u8>,
    ) -> Self {
        Self {
            name,
            original,
            payload,
            recovered,
        }
    }
}

pub(super) struct Observations {
    pub(super) import: Duration,
    pub(super) retrieval: Duration,
    pub(super) staging_bytes: u64,
}

#[derive(Clone, Copy)]
pub(super) enum Tool {
    Encoder,
    Decoder,
}

impl Tool {
    fn executable(self) -> &'static str {
        match self {
            Self::Encoder => "/cjxl",
            Self::Decoder => "/djxl",
        }
    }

    fn invoke(self, directory: &Path, args: &[&str]) -> Trial<Output> {
        Ok(Command::new(self.executable())
            .env_clear()
            .current_dir(directory)
            .args(args)
            .output()?)
    }

    pub(super) fn require_success(self, status: ExitStatus) -> Trial {
        if !status.success() {
            return Err(format!("{} exited with {status}", self.executable()).into());
        }
        Ok(())
    }
}

pub(super) fn stage(name: &'static str, original: &[u8]) -> Trial<PathBuf> {
    if !cfg!(target_os = "linux") || !original.starts_with(&[0xff, 0xd8]) {
        return Err("expected a synthetic JPEG on Linux".into());
    }
    let directory = Path::new("/work").join(name);
    fs::create_dir(&directory)?;
    let input = directory.join("input.jpg");
    fs::write(&input, original)?;
    let mut permissions = fs::metadata(&input)?.permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&input, permissions)?;
    Ok(directory)
}

pub(super) fn encode(directory: &Path, effort: Effort) -> Trial<Output> {
    Tool::Encoder.invoke(
        directory,
        &[
            "--lossless_jpeg=1",
            "--allow_jpeg_reconstruction=1",
            "--container=1",
            effort.option(),
            "--num_threads=0",
            "input.jpg",
            "trial.jxl",
        ],
    )
}

pub(super) fn run(
    name: &'static str,
    original: Vec<u8>,
    effort: Effort,
) -> Trial<(Files, Observations)> {
    let directory = stage(name, &original)?;
    let input = directory.join("input.jpg");
    let payload = directory.join("trial.jxl");
    let start = Instant::now();
    Tool::Encoder.require_success(encode(&directory, effort)?.status)?;
    let encoded = fs::read(&payload)?;
    let restored = reconstruct(&directory)?;
    if fs::read(&input)? != original {
        return Err("the original changed during the trial".into());
    }
    let exact = restored == original;
    let import = start.elapsed();
    let recovered = directory.join(RESTORED);
    let staging_bytes = measure::staging(&input, &payload, &recovered)?;
    fs::remove_file(recovered)?;
    fs::remove_file(input)?;
    fs::remove_file(&payload)?;
    fs::remove_dir(&directory)?;
    let retrieval = if exact {
        replay(&encoded, &original)?
    } else {
        Duration::ZERO
    };
    Ok((
        Files::new(name, original, encoded, restored),
        Observations {
            import,
            retrieval,
            staging_bytes,
        },
    ))
}

fn replay(encoded: &[u8], expected: &[u8]) -> Trial<Duration> {
    let directory = Path::new("/work/replay");
    fs::create_dir(directory)?;
    let payload = directory.join("trial.jxl");
    fs::write(&payload, encoded)?;
    let start = Instant::now();
    if reconstruct(directory)? != expected {
        return Err("inconsistent reconstruction from the saved candidate".into());
    }
    let retrieval = start.elapsed();
    fs::remove_file(directory.join(RESTORED))?;
    fs::remove_file(payload)?;
    fs::remove_dir(directory)?;
    Ok(retrieval)
}

fn reconstruct(directory: &Path) -> Trial<Vec<u8>> {
    let result = Tool::Decoder.invoke(
        directory,
        &[
            "--reconstruct_jpeg",
            "--num_threads=0",
            "trial.jxl",
            RESTORED,
        ],
    )?;
    Tool::Decoder.require_success(result.status)?;
    Ok(fs::read(directory.join(RESTORED))?)
}
