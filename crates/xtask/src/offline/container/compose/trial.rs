// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Isolated Compose creation and supervised execution on native CI hosts.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use super::{ExpectedState, Pair, configuration};
use crate::CheckResult;
use crate::offline::images::{self, Archive, Case};
use crate::offline::{self, Engine, SOCKET, container};

pub(in crate::offline) fn run(
    directory: &Path,
    [gallery, worker]: &[Archive; 2],
    previous: &BTreeSet<String>,
) -> CheckResult {
    use crate::offline::TrialImage;

    let name = std::env::var("SPWK_I0_PROJECT")?;
    let project = Project::new(directory, &name, [gallery.tag(), worker.tag()])?;
    let client = directory.join("docker-compose");
    if client.canonicalize()? != client || !client.is_file() {
        return Err("expected the staged Compose client".into());
    }
    project.execute(
        previous,
        offline::raw_output,
        |first, second| {
            let pair = Pair::new(
                &name,
                first,
                gallery.image_id(Engine::Docker)?,
                second,
                worker.image_id(Engine::Docker)?,
            )?;
            sequence(&pair, |step| match step {
                Step::Check(state) => pair.inspect(state, offline::raw_output),
                Step::Start(case, id) => {
                    let archive = match case {
                        Case::Gallery => gallery,
                        Case::Cpu => worker,
                        Case::Limits => return Err("unexpected Compose trial".into()),
                    };
                    archive.start(Engine::Docker, case, id)
                }
            })
        },
        |id| container::remove(Engine::Docker, id),
    )
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Step<'a> {
    Check(ExpectedState),
    Start(Case, &'a str),
}

pub(super) fn sequence<'a>(
    pair: &Pair<'a>,
    mut perform: impl FnMut(Step<'a>) -> CheckResult,
) -> CheckResult {
    perform(Step::Check(ExpectedState::Created))?;
    perform(Step::Start(Case::Gallery, pair.gallery.id))?;
    perform(Step::Check(ExpectedState::CLEAN_EXIT))?;
    perform(Step::Start(Case::Cpu, pair.worker.id))
}

pub(super) struct Project<'a> {
    directory: &'a Path,
    name: &'a str,
    tags: [&'a str; 2],
}

impl<'a> Project<'a> {
    pub(super) fn new(directory: &'a Path, name: &'a str, tags: [&'a str; 2]) -> CheckResult<Self> {
        super::validate_project(name)?;
        Ok(Self {
            directory,
            name,
            tags,
        })
    }

    fn command(&self) -> Command {
        let mut command = Command::new(self.directory.join("docker-compose"));
        command
            .current_dir(self.directory)
            .env_clear()
            .env("HOME", self.directory)
            .env("DOCKER_CONFIG", self.directory.join("config"))
            .env("COMPOSE_DISABLE_ENV_FILE", "1")
            .env("SPWK_I0_GALLERY", self.tags[0])
            .env("SPWK_I0_WORKER", self.tags[1])
            .args([SOCKET, "-p", self.name, "-f", configuration::NAME]);
        command
    }

    pub(super) fn create(&self) -> Command {
        let mut command = self.command();
        command.args(["create", "--no-build", "--pull", "never", "--no-recreate"]);
        command
    }

    pub(super) fn execute(
        &self,
        previous: &BTreeSet<String>,
        mut query: impl FnMut(&mut Command) -> CheckResult<String>,
        exercise: impl FnOnce(&str, &str) -> CheckResult,
        mut remove: impl FnMut(&str) -> CheckResult,
    ) -> CheckResult {
        configuration::verify(self.directory)?;
        query(self.command().args(["config", "--quiet"]))?;
        self.confirm_empty(&mut query)?;
        configuration::verify(self.directory)?;
        let created = query(&mut self.create());
        // A failed create can still leave either service behind.
        let gallery = self.locate("gallery", previous, &mut query);
        let worker = self.locate("worker", previous, &mut query);
        if matches!((&gallery, &worker), (Ok(Some(a)), Ok(Some(b))) if a == b) {
            let failure = Err("both Compose services claim the same container".into());
            let result = offline::finish(created.map(|_| ()), failure);
            return offline::finish(result, self.confirm_empty(&mut query));
        }
        let gallery = gallery.and_then(|id| self.owned("gallery", id, &mut query));
        let worker = worker.and_then(|id| self.owned("worker", id, &mut query));
        let mut result = created.and_then(|_| match (&gallery, &worker) {
            (Ok(Some(first)), Ok(Some(second))) => exercise(first, second),
            _ => Err("expected two verified Compose services".into()),
        });
        for id in [worker, gallery] {
            let cleanup = match id {
                Ok(Some(id)) => remove(&id),
                Ok(None) => Ok(()),
                Err(error) => Err(error),
            };
            result = offline::finish(result, cleanup);
        }
        offline::finish(result, self.confirm_empty(&mut query))
    }

    fn locate(
        &self,
        role: &str,
        previous: &BTreeSet<String>,
        query: &mut impl FnMut(&mut Command) -> CheckResult<String>,
    ) -> CheckResult<Option<String>> {
        let list = query(super::members(self.name).args([
            "--filter",
            &format!("label=com.docker.compose.service={role}"),
        ]))?;
        let Some(id) = one_id(&list)? else {
            return Ok(None);
        };
        if previous.contains(id) {
            return Err("Compose reused a direct installation container".into());
        }
        Ok(Some(id.to_owned()))
    }

    fn owned(
        &self,
        role: &str,
        candidate: Option<String>,
        query: &mut impl FnMut(&mut Command) -> CheckResult<String>,
    ) -> CheckResult<Option<String>> {
        let Some(id) = candidate else {
            return Ok(None);
        };
        let template = super::ownership(self.name, role) + "{{.ID}}";
        let owner =
            query(offline::docker().args(["container", "inspect", "--format", &template, &id]))?;
        if owner != format!("owned|{id}\n") {
            return Err("unexpected Compose cleanup identity".into());
        }
        Ok(Some(id))
    }

    fn confirm_empty(
        &self,
        query: &mut impl FnMut(&mut Command) -> CheckResult<String>,
    ) -> CheckResult {
        if query(&mut super::members(self.name))?.is_empty() {
            return Ok(());
        }
        Err("expected an empty Compose project".into())
    }
}

pub(super) fn one_id(list: &str) -> CheckResult<Option<&str>> {
    if list.is_empty() {
        return Ok(None);
    }
    let id = list.strip_suffix('\n').ok_or("incomplete Compose ID")?;
    images::validate_id(id)?;
    Ok(Some(id))
}
