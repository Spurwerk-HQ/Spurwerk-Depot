// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Short transactions and synchronisation points between two local sessions.

use std::fmt;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, ChildStdout, Stdio};

use super::Trial;
use super::cluster::Cluster;
use super::output::{Step, require_rows};

mod login;
mod peer;

pub(super) use login::Login;

pub(super) struct Session {
    child: Child,
    replies: BufReader<ChildStdout>,
}

impl Cluster {
    pub(super) fn session(&self, database: &str) -> Trial<Session> {
        self.open_session(database, "postgres")
    }

    pub(super) fn login(&self, database: &str, login: Login) -> Trial<Session> {
        let mut session = self.open_session(database, login.role())?;
        session.write("RESET ROLE;")?;
        session.check_peer(login, &[])?;
        Ok(session)
    }

    fn open_session(&self, database: &str, role: &str) -> Trial<Session> {
        let mut child = self
            .command("psql")
            .args([
                "-X",
                "-qAtw",
                "-v",
                "ON_ERROR_STOP=on",
                "-v",
                "VERBOSITY=sqlstate",
                "-U",
                role,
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
        require_rows(&self.sql(database, sql)?, expected)
    }
}

impl Session {
    pub(super) fn write(&mut self, sql: &str) -> Trial {
        let pipe = self.child.stdin.as_mut().ok_or("missing input pipe")?;
        writeln!(pipe, "{sql}")?;
        Ok(())
    }

    fn check_peer(&mut self, login: Login, expected: &[&str]) -> Trial {
        self.write(peer::IDENTITY)?;
        peer::verify(|| self.read_reply(), login, expected)
    }

    /// Ends a migration step and verifies its complete output and fresh session state.
    ///
    /// # Errors
    /// Fails if the transaction remains open, output differs or peer identity is wrong.
    pub(super) fn reset_migration(&mut self, expected: &[&str]) -> Trial {
        self.write("DISCARD ALL;")?;
        self.check_peer(Login::Migration, expected)
    }

    pub(super) fn row(&mut self) -> Trial<String> {
        let line = self.read_reply()?;
        if line.len() == line.trim().len() {
            return Ok(line);
        }
        Ok(line.trim().to_owned())
    }

    fn read_reply(&mut self) -> Trial<String> {
        let mut line = String::new();
        if self.replies.read_line(&mut line)? == 0 {
            let status = self.child.wait()?;
            return Err(format!("session ended before the expected result ({status})").into());
        }
        line.truncate(line.trim_end_matches(['\r', '\n']).len());
        Ok(line)
    }
}

pub(super) enum Response {
    Rows(String),
    Serialisation,
    UniqueViolation,
    PermissionDenied,
    WrongSchema,
    CheckViolation,
}

impl fmt::Debug for Response {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Rows(_) => "Rows",
            Self::Serialisation => "Serialisation",
            Self::UniqueViolation => "UniqueViolation",
            Self::PermissionDenied => "PermissionDenied",
            Self::WrongSchema => "WrongSchema",
            Self::CheckViolation => "CheckViolation",
        })
    }
}

impl Session {
    pub(super) fn finish(self) -> Trial<String> {
        match self.response()? {
            Response::Rows(rows) => Ok(rows),
            failure @ (Response::Serialisation
            | Response::UniqueViolation
            | Response::PermissionDenied
            | Response::WrongSchema
            | Response::CheckViolation) => {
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
                Some("55000") => return Ok(Response::WrongSchema),
                Some("23514") => return Ok(Response::CheckViolation),
                _ => {}
            }
        }
        Step::Query.verified(&output)?;
        Ok(Response::Rows(result.trim().to_owned()))
    }
}
