// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Bounded CLI processes with a single local listener per case.

use std::io::{self, BufRead, BufReader, Read};
use std::num::NonZeroU16;
use std::process::{Child, ChildStdout, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, SyncSender};
use std::thread;
use std::time::{Duration, Instant};

use crate::{Trial, observation};

const TIMEOUT: Duration = Duration::from_secs(8);
const POLL: Duration = Duration::from_millis(10);
const REPORT_LIMIT: u16 = 16 * 1024;

pub(crate) fn finish<T>(result: Trial<T>, cleanup: Trial) -> Trial<T> {
    match (result, cleanup) {
        (Ok(value), Ok(())) => Ok(value),
        (Err(first), Err(second)) => Err(format!("{first}. Cleanup failed: {second}").into()),
        (Err(error), Ok(())) | (Ok(_), Err(error)) => Err(error),
    }
}

fn wait(child: &mut Child) -> Trial<ExitStatus> {
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(status);
        }
        if start.elapsed() >= TIMEOUT {
            return Err("OpenSSL process exceeded its deadline".into());
        }
        thread::sleep(POLL);
    }
}

fn stop(child: &mut Child) -> Trial {
    if child.try_wait()?.is_none() {
        child.kill()?;
        child.wait()?;
    }
    Ok(())
}

pub(crate) struct Report {
    pub(crate) status: ExitStatus,
    pub(crate) output: String,
    pub(crate) errors: String,
}

fn read(pipe: impl Read) -> Trial<String> {
    let mut text = String::new();
    if pipe
        .take(u64::from(REPORT_LIMIT))
        .read_to_string(&mut text)?
        >= usize::from(REPORT_LIMIT)
    {
        return Err("OpenSSL report exceeded the trial limit".into());
    }
    Ok(text)
}

fn spawn(command: &mut Command) -> io::Result<Child> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
}

pub(crate) fn complete(command: &mut Command) -> Trial<Report> {
    let mut child = spawn(command)?;
    let status = finish(wait(&mut child), stop(&mut child))?;
    Ok(Report {
        status,
        output: read(child.stdout.take().ok_or("missing output pipe")?)?,
        errors: read(child.stderr.take().ok_or("missing error pipe")?)?,
    })
}

// Only the CLI's pre-connection address announcement is consumed.
fn listen(pipe: ChildStdout, ready: &SyncSender<NonZeroU16>) -> io::Result<()> {
    let mut reader = BufReader::new(pipe.take(u64::from(REPORT_LIMIT)));
    let mut line = String::new();
    while reader.read_line(&mut line)? > 0 {
        if let Some(port) = observation::port(&line) {
            ready
                .send(port)
                .map_err(|error| io::Error::other(error.to_string()))?;
            io::copy(&mut reader, &mut io::sink())?;
            break;
        }
        line.clear();
    }
    Ok(())
}

pub(crate) fn exchange(
    server: &mut Command,
    client: impl FnOnce(NonZeroU16) -> Trial<Report>,
) -> Trial<(Report, Report)> {
    let mut child = spawn(server)?;
    thread::scope(|scope| {
        let (ready, port) = mpsc::sync_channel(1);
        let mut listener = None;
        let work = || -> Trial<_> {
            let pipe = child.stdout.take().ok_or("missing listener output")?;
            listener =
                Some(thread::Builder::new().spawn_scoped(scope, move || listen(pipe, &ready))?);
            let report = client(port.recv_timeout(TIMEOUT)?)?;
            let status = wait(&mut child)?;
            let errors = read(child.stderr.take().ok_or("missing server error pipe")?)?;
            Ok((
                report,
                Report {
                    status,
                    output: String::new(),
                    errors,
                },
            ))
        };
        let result = finish(work(), stop(&mut child));
        if let Some(listener) = listener {
            listener
                .join()
                .map_err(|_panic| "listener reader stopped")??;
        }
        result
    })
}
