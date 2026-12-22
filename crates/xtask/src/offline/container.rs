// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Inspect a stopped trial container before running its entry point.

mod completion;
mod launch;
#[cfg(test)]
mod tests;

use std::process::Command;

pub(super) use completion::Completion;
pub(super) use launch::Launch;

use super::images::{USER, validate_id};
use super::{Engine, checked, finish};
use crate::CheckResult;

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Profile {
    Small,
    LimitTrial,
    Codec,
    Heif,
}

const PROCESS_LIMIT: &str = "16";
const MIB: u32 = 1 << 20;
const SCRATCH: &str = "/scratch:rw,nosuid,nodev,noexec,size=1m,mode=1777";

struct CpuLimit {
    cores: &'static str,
    nano_cpus: &'static str,
}

impl Profile {
    fn memory_mib(self) -> u32 {
        match self {
            Self::Small | Self::LimitTrial => 64,
            Self::Codec => 256,
            Self::Heif => 512,
        }
    }

    fn cpu(self) -> CpuLimit {
        match self {
            Self::Small | Self::LimitTrial => CpuLimit {
                cores: "0.1",
                nano_cpus: "100000000",
            },
            Self::Codec | Self::Heif => CpuLimit {
                cores: "1",
                nano_cpus: "1000000000",
            },
        }
    }

    fn create(self, engine: Engine) -> Command {
        let mut command = engine.command();
        let cpu = self.cpu().cores;
        let memory_mib = self.memory_mib();
        command
            .args([
                "create",
                "--network=none",
                "--pull=never",
                "--restart=no",
                "--read-only",
                "--cap-drop=ALL",
                "--security-opt=no-new-privileges",
                "--cgroupns=private",
                "--ipc=none",
            ])
            .arg(format!("--pids-limit={PROCESS_LIMIT}"))
            .arg(format!("--cpus={cpu}"))
            .arg(format!("--memory={memory_mib}m"))
            .arg(format!("--memory-swap={memory_mib}m"))
            .arg(format!("--user={USER}"));
        match engine {
            Engine::Docker => super::clear_proxies(&mut command),
            Engine::Podman => {
                command.args([
                    "--read-only-tmpfs=false",
                    "--http-proxy=false",
                    "--image-volume=ignore",
                ]);
                if self == Self::LimitTrial {
                    command.arg("--annotation=run.oci.systemd.subgroup=");
                }
            }
        }
        if self == Self::LimitTrial {
            command.arg(format!("--tmpfs={SCRATCH}"));
        }
        command
    }
}

const SINGLE_RUN: &str = concat!(
    r#"{{if and (eq .HostConfig.RestartPolicy.Name "no") "#,
    "(eq .HostConfig.RestartPolicy.MaximumRetryCount 0) ",
    "(eq .HostConfig.AutoRemove false) (eq .RestartCount 0)}}single{{else}}unexpected{{end}}|",
);

fn require_single_run(report: &str) -> CheckResult<&str> {
    report.strip_prefix("single|").ok_or_else(|| {
        "container may restart, has restarted or may be removed automatically".into()
    })
}

const SETTINGS: &str = concat!(
    "{{.ID}}|{{.Image}}|{{.Config.User}}|{{.State.Running}}|",
    "{{.HostConfig.NetworkMode}}|{{.HostConfig.Privileged}}|{{.HostConfig.ReadonlyRootfs}}|",
    "{{.HostConfig.PublishAllPorts}}|{{range .HostConfig.SecurityOpt}}{{.}},{{end}}|",
    "{{if or .HostConfig.Binds .HostConfig.CapAdd .HostConfig.Devices ",
    ".HostConfig.PortBindings .Mounts}}extra{{else}}none{{end}}|",
    "{{.HostConfig.Memory}}|{{.HostConfig.MemorySwap}}|{{.HostConfig.PidsLimit}}|",
);
const TMPFS: &str = "{{range $path, $options := .HostConfig.Tmpfs}}{{$path}}:{{$options}};{{end}}";

/// Checks the stopped process environment without exporting keys or values.
fn proxy_checks() -> String {
    let names = super::PROXY_NAMES.map(|name| format!("{name:?}")).join(" ");
    let verdict = |source: &str| {
        [
            "{{$blocked := false}}{{range ",
            source,
            r#"}}{{$key := index (split . "=") 0}}{{if and (eq (upper $key) "#,
            &names,
            r#") (ne . (print $key "="))}}{{$blocked = true}}{{end}}{{end}}"#,
            "{{if $blocked}}blocked{{else}}clear{{end}}|",
        ]
        .concat()
    };
    // Empty entries on either side must not hide a mixed-case assignment.
    let control = r#"(split "HTTP_PROXY=|Http_Proxy=synthetic=value|http_proxy=" "|")"#;
    verdict(".Config.Env") + &verdict(control)
}

fn projection(engine: Engine, launch: Launch) -> CheckResult<String> {
    let cpu = match engine {
        Engine::Docker => "{{.HostConfig.NanoCPUs}}|",
        Engine::Podman => "{{.HostConfig.NanoCpus}}|",
    };
    let confinement = match engine {
        Engine::Docker => concat!(
            r#"{{if and (eq .HostConfig.CgroupnsMode "private") (eq .HostConfig.PidMode "") "#,
            r#"(eq .HostConfig.IpcMode "none") (eq .HostConfig.UTSMode "")}}"#,
            "private{{else}}unexpected{{end}}|",
            "{{range .HostConfig.CapDrop}}{{.}},{{end}}|",
            "{{if .HostConfig.DeviceRequests}}extra{{else}}none{{end}}|",
        ),
        Engine::Podman => concat!(
            r#"{{if and (eq .HostConfig.CgroupMode "private") (eq .HostConfig.PidMode "private") "#,
            r#"(eq .HostConfig.IpcMode "none") (eq .HostConfig.UTSMode "private")}}"#,
            "private{{else}}unexpected{{end}}|",
            "{{if or .BoundingCaps .EffectiveCaps}}extra{{else}}none{{end}}|",
        ),
    };
    let condition = launch.condition(engine)?;
    let proxies = proxy_checks();
    Ok(format!(
        "{SINGLE_RUN}{proxies}{SETTINGS}{cpu}{{{{if and {condition}}}}}ready{{{{else}}}}unexpected{{{{end}}}}|{confinement}{TMPFS}"
    ))
}

fn verify(engine: Engine, id: &str, image: &str, profile: Profile, report: &str) -> CheckResult {
    let line = require_single_run(report)?
        .strip_prefix("clear|blocked|")
        .ok_or("unexpected proxy settings or failed proxy control")?
        .strip_suffix('\n')
        .ok_or("incomplete container inspection")?;
    let mut fields = line.split('|');
    for (expected, description) in [
        (id, "ID"),
        (image, "image ID"),
        (USER, "account"),
        ("false", "running state"),
        ("none", "network mode"),
        ("false", "privileged mode"),
        ("true", "read-only root"),
        ("false", "port publication"),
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
    let memory = (profile.memory_mib() * MIB).to_string();
    let nano_cpus = profile.cpu().nano_cpus;
    for (expected, description) in [
        (memory.as_str(), "memory"),
        (memory.as_str(), "memory and swap"),
        (PROCESS_LIMIT, "process"),
        (nano_cpus, "CPU"),
    ] {
        if fields.next() != Some(expected) {
            return Err(format!("unexpected container {description} limit").into());
        }
    }
    if fields.next() != Some("ready") {
        return Err("unexpected container command or initial state".into());
    }
    if fields.next() != Some("private") {
        return Err("unexpected cgroup, PID, IPC or UTS namespace mode".into());
    }
    if engine == Engine::Docker && fields.next() != Some("ALL,") {
        return Err("expected all container capabilities to be dropped".into());
    }
    if fields.next() != Some("none") {
        return Err("unexpected container device requests or capabilities".into());
    }
    let scratch = match (engine, profile) {
        (Engine::Docker, Profile::LimitTrial) => format!("{SCRATCH};"),
        (Engine::Podman, Profile::LimitTrial) => format!("{SCRATCH},rprivate,tmpcopyup;"),
        (_, Profile::Small | Profile::Codec | Profile::Heif) => String::new(),
    };
    if !fields.eq([scratch.as_str()]) {
        return Err("unexpected container tmpfs layout".into());
    }
    Ok(())
}

pub(super) fn inspect(
    engine: Engine,
    id: &str,
    image: &str,
    profile: Profile,
    launch: Launch,
) -> CheckResult {
    let output = engine
        .command()
        .args([
            "container",
            "inspect",
            "--format",
            &projection(engine, launch)?,
            id,
        ])
        .output()?;
    if !output.status.success() {
        return Err(format!("{engine:?} container inspection failed: {}", output.status).into());
    }
    verify(engine, id, image, profile, str::from_utf8(&output.stdout)?)
}

pub(super) fn exercise(
    engine: Engine,
    launch: Launch,
    image: &str,
    profile: Profile,
    start: impl FnOnce(&str) -> CheckResult<Completion>,
) -> CheckResult {
    with_stopped(engine, launch, image, profile, |id| {
        start(id)?.inspect(engine, id)
    })
}

pub(super) fn with_stopped(
    engine: Engine,
    launch: Launch,
    image: &str,
    profile: Profile,
    next: impl FnOnce(&str) -> CheckResult,
) -> CheckResult {
    let id = checked(&mut launch.create(engine, image, profile))?;
    validate_id(&id)?;
    let result = inspect(engine, &id, image, profile, launch).and_then(|()| next(&id));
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
