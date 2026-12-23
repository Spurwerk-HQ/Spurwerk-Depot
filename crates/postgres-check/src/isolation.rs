// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Engine inspection before creating a disposable database.

#[cfg(test)]
mod tests;

use std::{env, str};

use spwk_depot_container_check::api as container_check;

use crate::engine::{self, Engine};
use crate::{Trial, driver};

#[derive(Clone, Copy)]
pub(super) enum DriverMount {
    Absent,
    ReadOnly,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum Phase {
    Created,
    Running,
}

const MEMORY_BYTES: &str = "536870912";
const PROCESS_LIMIT: &str = "64";
const ONE_CPU_IN_NANO_CPUS: &str = "1000000000";
const SHARED_MEMORY_BYTES: &str = "67108864";

const IDENTITY: &str = "{{.ID}}|{{.Image}}|";
const IPC: &str = r#"|{{eq .HostConfig.IpcMode "private"}}|"#;
const SETTINGS: &str = concat!(
    "|{{.Config.User}}|{{.State.Status}}|{{.State.Running}}|",
    r#"{{if and .HostConfig.AutoRemove (eq .Path "sleep") "#,
    r#"(eq (len .Args) 1) (eq (index .Args 0) "300")}}bounded{{else}}unexpected{{end}}|"#,
    "{{.HostConfig.NetworkMode}}|",
    "{{.HostConfig.Privileged}}|{{.HostConfig.ReadonlyRootfs}}|{{.HostConfig.PublishAllPorts}}|",
    "{{range .HostConfig.SecurityOpt}}{{.}},{{end}}|",
    "{{if or .HostConfig.CapAdd .HostConfig.Devices .HostConfig.PortBindings}}extra{{end}}|",
    "{{.HostConfig.Memory}}|{{.HostConfig.MemorySwap}}|{{.HostConfig.PidsLimit}}|",
);
const MOUNTS: &str = concat!(
    "|{{range .Mounts}}{{.Type}}:{{.Destination}}:{{.RW}},{{end}}|",
    "{{range $path, $options := .HostConfig.Tmpfs}}{{$path}}:{{$options}};{{end}}|",
);

fn projection(engine: Engine) -> String {
    let (manifest, namespaces, cpu, limits) = match engine {
        Engine::Docker => (
            "{{with .ImageManifestDescriptor}}{{.Digest}}{{end}}",
            concat!(
                r#"{{eq .HostConfig.PidMode ""}}|{{eq .HostConfig.UTSMode ""}}|"#,
                r#"{{eq .HostConfig.CgroupnsMode "private"}}"#,
            ),
            "{{.HostConfig.NanoCPUs}}",
            concat!(
                "{{.HostConfig.ShmSize}}|{{range .HostConfig.CapDrop}}{{.}},{{end}}|",
                "{{if or .HostConfig.Binds .HostConfig.DeviceRequests}}extra{{end}}",
            ),
        ),
        Engine::RootlessPodman => (
            "",
            concat!(
                r#"{{eq .HostConfig.PidMode "private"}}|{{eq .HostConfig.UTSMode "private"}}|"#,
                r#"{{eq .HostConfig.CgroupMode "private"}}"#,
            ),
            "{{.HostConfig.NanoCpus}}",
            "{{if or .BoundingCaps .EffectiveCaps}}extra{{end}}",
        ),
    };
    let preflight = container_check::preflight_projection();
    format!("{preflight}{IDENTITY}{manifest}{IPC}{namespaces}{SETTINGS}{cpu}{MOUNTS}{limits}")
}

pub(super) fn check(engine: Engine, id: &str, driver: DriverMount, phase: Phase) -> Trial {
    let output = engine
        .command()
        .args(["container", "inspect", "--format", &projection(engine), id])
        .output()?;
    if !output.status.success() {
        return Err("database container inspection failed".into());
    }
    verify(engine, id, driver, phase, str::from_utf8(&output.stdout)?)
}

fn verify(engine: Engine, id: &str, driver: DriverMount, phase: Phase, report: &str) -> Trial {
    let line = container_check::strip_preflight(report)
        .ok_or("database health check, proxy settings or failed control")?
        .strip_suffix('\n')
        .ok_or("incomplete database inspection")?;
    let mut fields = line.split('|');
    if fields.next() != Some(id) {
        return Err("unexpected database container ID".into());
    }
    let image = fields.next().ok_or("missing database image ID")?;
    let manifest = fields.next().ok_or("missing database manifest field")?;
    verify_image(engine, image, manifest)?;
    let (status, running) = match phase {
        Phase::Created => ("created", "false"),
        Phase::Running => ("running", "true"),
    };
    for (expected, name) in [
        ("true", "private IPC namespace"),
        ("true", "private PID namespace"),
        ("true", "private UTS namespace"),
        ("true", "private cgroup namespace"),
        ("postgres", "user"),
        (status, "lifecycle state"),
        (running, "running state"),
        ("bounded", "command or automatic removal"),
        ("none", "network mode"),
        ("false", "privileged mode"),
        ("true", "read-only root"),
        ("false", "port publication"),
    ] {
        if fields.next() != Some(expected) {
            return Err(format!("unexpected database container {name}").into());
        }
    }
    if !matches!(
        fields.next(),
        Some("no-new-privileges," | "no-new-privileges:true,")
    ) {
        return Err("unexpected database security options".into());
    }
    if fields.next() != Some("") {
        return Err("unexpected database capabilities, devices or published ports".into());
    }
    for (expected, name) in [
        (MEMORY_BYTES, "memory"),
        (MEMORY_BYTES, "memory and swap"),
        (PROCESS_LIMIT, "process"),
        (ONE_CPU_IN_NANO_CPUS, "CPU"),
    ] {
        if fields.next() != Some(expected) {
            return Err(format!("unexpected database {name} limit").into());
        }
    }
    verify_storage(engine, driver, phase, fields)
}

fn verify_storage<'a>(
    engine: Engine,
    driver: DriverMount,
    phase: Phase,
    mut fields: impl Iterator<Item = &'a str>,
) -> Trial {
    let mount = fields.next().ok_or("missing database mount report")?;
    let permitted = match driver {
        DriverMount::Absent => mount.is_empty(),
        DriverMount::ReadOnly => {
            mount
                .strip_prefix("bind:")
                .and_then(|path| path.strip_suffix(":false,"))
                == Some(driver::PROGRAM)
        }
    };
    if !permitted {
        return Err("unexpected database bind mounts or volumes".into());
    }
    if fields.next() != Some(tmpfs(engine, phase).as_str()) {
        return Err("unexpected database tmpfs layout".into());
    }
    let confined = match engine {
        Engine::Docker => fields.eq([SHARED_MEMORY_BYTES, "ALL,", ""]),
        Engine::RootlessPodman => fields.eq([""]),
    };
    if !confined {
        return Err("unexpected database confinement or shared memory".into());
    }
    Ok(())
}

fn tmpfs(engine: Engine, phase: Phase) -> String {
    let (shared, defaults) = match engine {
        Engine::Docker => ("", ""),
        Engine::RootlessPodman => (
            "/dev/shm:rw,noexec,nosuid,nodev,size=64m,mode=1777,rprivate,tmpcopyup;",
            ",rprivate,tmpcopyup",
        ),
    };
    let owner = match (engine, phase) {
        (Engine::RootlessPodman, Phase::Created) => "U",
        (Engine::Docker, _) | (Engine::RootlessPodman, Phase::Running) => "uid=999,gid=999",
    };
    format!(
        "{shared}/run/postgresql:rw,noexec,nosuid,nodev,size=1m,{owner},mode=0700{defaults};\
         /var/lib/postgresql:rw,noexec,nosuid,nodev,size=192m,{owner},mode=0700{defaults};"
    )
}

fn verify_image(engine: Engine, image: &str, manifest: &str) -> Trial {
    let platform = engine::platform(env::consts::ARCH)?;
    let matches = match engine {
        Engine::RootlessPodman => image == platform.config && manifest.is_empty(),
        Engine::Docker => {
            let native = image.strip_prefix("sha256:") == Some(platform.config);
            let index = engine::IMAGE
                .trim()
                .split_once('@')
                .map(|(_, digest)| digest);
            let reviewed = manifest.strip_prefix("sha256:") == Some(platform.manifest);
            (native && manifest.is_empty()) || ((native || index == Some(image)) && reviewed)
        }
    };
    if !matches {
        return Err("unexpected database image or native platform".into());
    }
    Ok(())
}
