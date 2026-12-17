// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Short transactions and synchronisation points between two local sessions.

use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, ChildStdout, Stdio};

use super::Trial;
use super::cluster::{self, Cluster};

pub(super) struct Session {
    child: Child,
    replies: BufReader<ChildStdout>,
}

impl Cluster {
    pub(super) fn session(&self, database: &str) -> Trial<Session> {
        let mut child = self
            .command("psql")
            .args([
                "-X",
                "-qAtw",
                "-v",
                "ON_ERROR_STOP=on",
                "-v",
                "VERBOSITY=sqlstate",
                "-d",
                database,
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let replies = BufReader::new(child.stdout.take().ok_or("missing output pipe")?);
        Ok(Session { child, replies })
    }

    pub(super) fn sql(&self, database: &str, statement: &str) -> Trial<String> {
        let mut session = self.session(database)?;
        session.write(statement)?;
        session.finish()
    }

    pub(super) fn expect(&self, database: &str, sql: &str, expected: &str) -> Trial {
        let actual = self.sql(database, sql)?;
        if actual != expected {
            return Err(format!("expected {expected:?}, found {actual:?}").into());
        }
        Ok(())
    }
}

impl Session {
    pub(super) fn write(&mut self, sql: &str) -> Trial {
        let pipe = self.child.stdin.as_mut().ok_or("missing input pipe")?;
        writeln!(pipe, "{sql}")?;
        Ok(())
    }

    pub(super) fn row(&mut self) -> Trial<String> {
        let mut line = String::new();
        if self.replies.read_line(&mut line)? == 0 {
            let status = self.child.wait()?;
            return Err(format!("session ended before the expected result ({status})").into());
        }
        Ok(line.trim().to_owned())
    }
}

#[derive(Debug)]
pub(super) enum Response {
    Rows(String),
    Serialisation,
    UniqueViolation,
    PermissionDenied,
}

impl Session {
    pub(super) fn finish(self) -> Trial<String> {
        match self.response()? {
            Response::Rows(rows) => Ok(rows),
            failure @ (Response::Serialisation
            | Response::UniqueViolation
            | Response::PermissionDenied) => {
                Err(format!("unexpected database result: {failure:?}").into())
            }
        }
    }

    pub(super) fn response(mut self) -> Trial<Response> {
        drop(self.child.stdin.take());
        let mut result = String::new();
        self.replies.read_to_string(&mut result)?;
        let output = self.child.wait_with_output()?;
        // psql exits with 3 for script errors under ON_ERROR_STOP.
        if output.status.code() == Some(3) {
            let error = std::str::from_utf8(&output.stderr)?;
            match error.split_whitespace().last() {
                Some("40001") => return Ok(Response::Serialisation),
                Some("23505") => return Ok(Response::UniqueViolation),
                Some("42501") => return Ok(Response::PermissionDenied),
                _ => {}
            }
        }
        cluster::verified(output)?;
        Ok(Response::Rows(result.trim().to_owned()))
    }
}
