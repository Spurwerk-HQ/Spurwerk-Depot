// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Inspect a stopped trial container before running its entry point.

#[cfg(test)]
mod tests;

use std::process::Command;

use super::images::{USER, validate_id};
use super::{Engine, checked, finish};
use crate::CheckResult;

#[derive(Clone, Copy)]
pub(super) enum Scratch {
    Absent,
    Private,
}

const SETTINGS: &str = concat!(
    "{{.Image}}|{{.Config.User}}|{{.State.Running}}|",
    "{{.HostConfig.NetworkMode}}|{{.HostConfig.Privileged}}|{{.HostConfig.ReadonlyRootfs}}|",
    "{{range .HostConfig.SecurityOpt}}{{.}},{{end}}|",
    "{{if or .HostConfig.Binds .HostConfig.CapAdd .HostConfig.Devices ",
    ".HostConfig.PortBindings .Mounts}}extra{{else}}none{{end}}|",
    "{{range $path, $_ := .HostConfig.Tmpfs}}{{$path}},{{end}}",
);

fn verify(settings: &str, image: &str, scratch: Scratch) -> CheckResult {
    let mut fields = settings.split('|');
    for (expected, description) in [
        (image, "image ID"),
        (USER, "account"),
        ("false", "running state"),
        ("none", "network mode"),
        ("false", "privileged mode"),
        ("true", "read-only root"),
    ] {
        if fields.next() != Some(expected) {
            return Err(format!("unexpected container {description}").into());
        }
    }
    if !matches!(
        fields.next(),
        Some("no-new-privileges," | "no-new-privileges:true,")
    ) {
        return Err("unexpected container security options".into());
    }
    if fields.next() != Some("none") {
        return Err("unexpected mounts, devices, capabilities or ports".into());
    }
    let expected = match scratch {
        Scratch::Absent => "",
        Scratch::Private => "/scratch,",
    };
    if fields.next() != Some(expected) || fields.next().is_some() {
        return Err("unexpected container tmpfs layout".into());
    }
    Ok(())
}

pub(super) fn exercise(
    engine: Engine,
    create: &mut Command,
    image: &str,
    scratch: Scratch,
    start: impl FnOnce(&str) -> CheckResult,
) -> CheckResult {
    let id = checked(create)?;
    validate_id(&id)?;
    let result =
        checked(
            engine
                .command()
                .args(["container", "inspect", "--format", SETTINGS, &id]),
        )
        .and_then(|settings| verify(&settings, image, scratch))
        .and_then(|()| start(&id));
    finish(result, remove(engine, &id))
}

fn remove(engine: Engine, id: &str) -> CheckResult {
    if checked(engine.command().args(["rm", "--force", id]))? != id {
        return Err("unexpected container removal result".into());
    }
    let remaining = checked(engine.command().args([
        "ps",
        "--all",
        "--quiet",
        "--filter",
        &format!("id={id}"),
    ]))?;
    if !remaining.is_empty() {
        return Err("trial container still present".into());
    }
    Ok(())
}
