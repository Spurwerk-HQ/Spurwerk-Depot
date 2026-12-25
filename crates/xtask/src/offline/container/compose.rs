// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Read-only verification of the two stopped Compose probes on hosted Linux.

use std::ffi::OsString;
use std::process::Command;

use super::super::images::{self, Case};
use super::super::{Engine, docker, raw_output, require_host};
use super::ExpectedState;
use crate::CheckResult;

const USAGE: &str = concat!(
    "usage: cargo xtask inspect-compose <project> ",
    "<gallery-id> <gallery-image> <worker-id> <worker-image> [--after-gallery]"
);

fn gallery_state(mut tail: impl Iterator<Item = OsString>) -> CheckResult<ExpectedState> {
    match (tail.next(), tail.next()) {
        (None, None) => Ok(ExpectedState::Created),
        (Some(flag), None) if flag == "--after-gallery" => Ok(ExpectedState::CLEAN_EXIT),
        _ => Err(USAGE.into()),
    }
}

pub(crate) fn inspect_pair(mut args: impl Iterator<Item = OsString>) -> CheckResult {
    let inputs: [_; 5] =
        std::array::from_fn(|_| args.next().and_then(|arg| arg.into_string().ok()));
    let [
        Some(project),
        Some(gallery),
        Some(web),
        Some(worker),
        Some(media),
    ] = inputs
    else {
        return Err(USAGE.into());
    };
    let state = gallery_state(args)?;
    let pair = Pair::new(&project, &gallery, &web, &worker, &media)?;
    require_host(Engine::Docker)?;
    pair.inspect(state, raw_output)
}

pub(in crate::offline) mod configuration;
pub(in crate::offline) mod trial;

fn validate_project(project: &str) -> CheckResult {
    let suffix = project
        .strip_prefix("depot-i0-")
        .ok_or("expected an I0 project")?;
    if suffix.len() != 32
        || !suffix
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return Err("expected the lower-case project identifier".into());
    }
    Ok(())
}

fn members(project: &str) -> Command {
    let mut list = docker();
    // A third matching ID is sufficient to disprove exclusive membership.
    list.args([
        "ps",
        "--all",
        "--quiet",
        "--no-trunc",
        "--last=3",
        "--filter",
    ])
    .arg(format!("label=com.docker.compose.project={project}"));
    list
}

struct Probe<'a> {
    id: &'a str,
    image: &'a str,
}

impl<'a> Probe<'a> {
    fn new(id: &'a str, image: &'a str) -> CheckResult<Self> {
        images::validate_id(id)?;
        images::sha256_digest(image)?;
        Ok(Self { id, image })
    }
}

struct Pair<'a> {
    project: &'a str,
    gallery: Probe<'a>,
    worker: Probe<'a>,
}

impl<'a> Pair<'a> {
    fn new(
        project: &'a str,
        gallery: &'a str,
        web: &'a str,
        worker: &'a str,
        media: &'a str,
    ) -> CheckResult<Self> {
        validate_project(project)?;
        if gallery == worker || web == media {
            return Err("the two probes require distinct containers and images".into());
        }
        Ok(Self {
            project,
            gallery: Probe::new(gallery, web)?,
            worker: Probe::new(worker, media)?,
        })
    }

    fn inspect(
        &self,
        gallery_state: ExpectedState,
        mut query: impl FnMut(&mut Command) -> CheckResult<String>,
    ) -> CheckResult {
        self.check_members(&query(&mut members(self.project))?)?;
        for (service, case, probe, state) in [
            ("gallery", Case::Gallery, &self.gallery, gallery_state),
            ("worker", Case::Cpu, &self.worker, ExpectedState::Created),
        ] {
            let (profile, launch) = images::launch(case);
            let template = ownership(self.project, service)
                + &super::projection(Engine::Docker, launch, state)?;
            let report =
                query(docker().args(["container", "inspect", "--format", &template, probe.id]))?;
            let body = report
                .strip_prefix("owned|")
                .ok_or("unexpected Compose ownership")?;
            super::verify(Engine::Docker, probe.id, probe.image, profile, state, body)?;
        }
        self.check_members(&query(&mut members(self.project))?)
    }

    fn check_members(&self, listing: &str) -> CheckResult {
        let gallery = self.gallery.id;
        let worker = self.worker.id;
        let ids = listing
            .strip_suffix('\n')
            .and_then(|line| line.split_once('\n'));
        if ids != Some((gallery, worker)) && ids != Some((worker, gallery)) {
            return Err("expected exactly the two selected Compose containers".into());
        }
        Ok(())
    }
}

fn ownership(project: &str, service: &str) -> String {
    format!(
        concat!(
            "{{{{range $key, $_ := .Config.Labels}}}}",
            r#"{{{{if eq $key "com.docker.compose.hook"}}}}"#,
            "hook|{{{{end}}}}{{{{end}}}}",
            r#"{{{{if and (eq (index .Config.Labels "com.docker.compose.project") {:?}) "#,
            r#"(eq (index .Config.Labels "com.docker.compose.service") {:?}) "#,
            r#"(eq (index .Config.Labels "com.docker.compose.container-number") "1") "#,
            r#"(eq (index .Config.Labels "com.docker.compose.oneoff") "False")"#,
            "}}}}owned|{{{{end}}}}",
        ),
        project, service,
    )
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod trial_tests;
