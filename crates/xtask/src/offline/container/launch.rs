// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A fixed process for creation and verification of one stopped probe.

use std::fmt::Write as _;
use std::process::Command;

use super::{Engine, Profile};

#[derive(Clone, Copy)]
pub(in crate::offline) enum Launch {
    Entrypoint {
        program: &'static str,
        arguments: &'static [&'static str],
    },
    Worker {
        program: &'static str,
        flag: Option<&'static str>,
    },
}

impl Launch {
    fn process(&self) -> (&'static str, &[&'static str]) {
        match self {
            Self::Entrypoint { program, arguments } => (program, arguments),
            Self::Worker { program, flag } => (program, flag.as_slice()),
        }
    }

    pub(in crate::offline) fn create(
        self,
        engine: Engine,
        image: &str,
        profile: Profile,
    ) -> Command {
        let mut command = profile.create(engine);
        let (program, arguments) = self.process();
        command.arg(image);
        if matches!(self, Self::Worker { .. }) {
            command.arg(format!("/{program}"));
        }
        command.args(arguments);
        command
    }

    /// Compares fixed trial literals inside the engine without printing observed arguments.
    pub(super) fn condition(self, engine: Engine) -> Result<String, std::fmt::Error> {
        let (program, arguments) = self.process();
        let path = format!("/{program}");
        let mut condition = format!(r#"(eq .State.Status "created") (eq .Path {path:?})"#);
        if engine == Engine::Podman && arguments.is_empty() {
            // Podman 4.9.3 keeps argv[0] in Args for a one-word worker command.
            write!(
                condition,
                " (eq (len .Args) 1) (eq (index .Args 0) {path:?}) \
                 (eq (len .Config.Cmd) 1) (eq (index .Config.Cmd 0) {path:?})"
            )?;
        } else {
            write!(condition, " (eq (len .Args) {})", arguments.len())?;
            for (index, argument) in arguments.iter().enumerate() {
                write!(condition, " (eq (index .Args {index}) {argument:?})")?;
            }
        }
        Ok(condition)
    }
}
