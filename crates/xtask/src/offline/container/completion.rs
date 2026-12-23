// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Expected engine state after a successful trial or a deliberate deadline test.

use super::{Engine, Profile, SINGLE_RUN, checked, require_single_run};
use crate::CheckResult;

const EXIT_STATE: &str = "{{.State.Status}}:{{.State.ExitCode}}:{{.State.OOMKilled}}";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ExpectedState {
    Created,
    CleanExit,
}

impl ExpectedState {
    pub(super) fn projection(self, command: &str) -> String {
        let (guard, result) = match self {
            Self::Created => (r#"(eq .State.Status "created") "#, "ready"),
            Self::CleanExit => ("", EXIT_STATE),
        };
        format!("{{{{if and {guard}{command}}}}}{result}{{{{else}}}}unexpected{{{{end}}}}|")
    }

    pub(super) fn verify(self, field: &str) -> CheckResult {
        match self {
            Self::Created if field == "ready" => Ok(()),
            Self::Created => Err("unexpected container command or initial state".into()),
            Self::CleanExit => Completion::Clean.verify_exit(field),
        }
    }
}

#[derive(Clone, Copy)]
pub(in crate::offline) enum Completion {
    Clean,
    ChildLimit,
    ForcedStop,
}

impl Profile {
    pub(in crate::offline) fn completion(self) -> Completion {
        match self {
            Self::LimitTrial => Completion::ChildLimit,
            Self::Small | Self::Codec | Self::Heif => Completion::Clean,
        }
    }
}

impl Completion {
    pub(in crate::offline) fn inspect(self, engine: Engine, id: &str) -> CheckResult {
        let state = checked(engine.command().args([
            "container",
            "inspect",
            "--format",
            &format!("{SINGLE_RUN}{EXIT_STATE}"),
            id,
        ]))?;
        self.verify(&state)
    }

    pub(in crate::offline) fn verify(self, state: &str) -> CheckResult {
        self.verify_exit(require_single_run(state)?)
    }

    fn verify_exit(self, state: &str) -> CheckResult {
        let valid = match self {
            Self::Clean => state == "exited:0:false",
            // The limit probe separately proves a single child OOM kill from cgroup counters.
            Self::ChildLimit => matches!(state, "exited:0:false" | "exited:0:true"),
            Self::ForcedStop => state == "exited:137:false",
        };
        if !valid {
            return Err("unexpected container exit status or memory termination".into());
        }
        Ok(())
    }
}
