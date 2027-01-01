// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Round-trip individual native scratch images through a signed archive trial.

pub(super) mod bill;
pub(super) mod deployment;
mod embedded;
mod footprint;
mod identity;
mod layout;
mod run;
mod seed;
mod tags;
#[cfg(test)]
mod tests;

use std::fs::File;
use std::io::{self, Read, Write as _};
use std::path::{Path, PathBuf};
use std::process::{self, ChildStdout, Command, Stdio};
use std::time::{Instant, SystemTime};

use footprint::Footprint;
pub(super) use identity::sha256_digest;
use identity::{Identity, Members};
pub(super) use run::{Case, launch};

use super::tool::{MAX_MEMBER_BYTES, require_archive};
use super::{Engine, Tool, TrialImage, checked, container, docker, platform};
use crate::CheckResult;

pub(super) fn validate_id(value: &str) -> CheckResult {
    identity::validate_digest(value)
}

pub(super) const USER: &str = "65532:65532";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Role {
    Gallery,
    Preview,
}

impl Role {
    fn name(self) -> &'static str {
        match self {
            Self::Gallery => "gallery",
            Self::Preview => "preview-probe",
        }
    }

    pub(super) fn seed_name(self) -> String {
        format!("{}.tar", self.name())
    }

    pub(super) fn archive_name(self) -> String {
        format!("{}.image.tar", self.name())
    }

    fn binary_path(self) -> PathBuf {
        let target = format!("{}-unknown-linux-musl", std::env::consts::ARCH);
        Path::new("target")
            .join(target)
            .join("debug")
            .join(self.executable())
    }

    fn executable(self) -> &'static str {
        match self {
            Self::Gallery => "spwk-depot-gallery",
            Self::Preview => "spwk-depot-preview-probe",
        }
    }
}

#[derive(Debug)]
pub(super) struct Archive {
    path: PathBuf,
    identity: Identity,
    tar_digest: String,
    binary_digest: String,
    embedded: Vec<serde_json::Value>,
    footprint: Footprint,
}

impl Archive {
    pub(super) fn tag(&self) -> &str {
        &self.identity.tag
    }

    pub(super) fn image_id(&self, engine: Engine) -> CheckResult<&str> {
        match engine {
            Engine::Docker => Ok(&self.identity.docker_id),
            Engine::Podman => self.identity.config_digest(),
        }
    }
}

impl TrialImage for Archive {
    fn require_free_tag(&self, engine: Engine) -> CheckResult {
        tags::require_free(engine, &self.identity.tag, checked)
    }

    fn with_loaded(&self, engine: Engine, next: impl FnOnce() -> CheckResult) -> CheckResult {
        let host = platform()?;
        let image = self.image_id(engine)?;
        let archive_bytes = self.path.metadata()?.len();
        let started = Instant::now();
        checked(engine.command().args(["load", "--input"]).arg(&self.path))?;
        let elapsed = started.elapsed();
        tags::with_verified(engine, &self.identity, image, host, checked, |size| {
            self.footprint
                .check(engine, self.identity.role, size, io::stdout().lock())?;
            writeln!(
                io::stdout().lock(),
                "Offline load {host} {engine:?} {} archive_bytes={archive_bytes} \
                 image_bytes={size} load_us={}",
                self.identity.role.name(),
                elapsed.as_micros()
            )?;
            next()
        })
    }

    fn with_stopped(
        &self,
        engine: Engine,
        case: Case,
        next: impl FnOnce(&str) -> CheckResult,
    ) -> CheckResult {
        if self.identity.role != case.role() {
            return Err("trial does not match the installed role".into());
        }
        let (profile, launch) = launch(case);
        container::with_stopped(engine, launch, self.image_id(engine)?, profile, next)
    }

    fn start(&self, engine: Engine, case: Case, id: &str) -> CheckResult {
        run::exercise(engine, case, self.image_id(engine)?, id)
    }
}

/// Saves one new, named image in a private trial directory.
pub(super) fn save(root: &Path, role: Role, tool: &Tool) -> CheckResult<Archive> {
    let part = role.name();
    let input = root.join(role.seed_name());
    let (binary_digest, embedded) = match role {
        Role::Gallery => {
            let export = super::runner_temp()?.join("gallery-export");
            embedded::inspect(&role.binary_path(), &export, tool)?
        }
        Role::Preview => (tool.sha256(&role.binary_path())?, Vec::new()),
    };
    let executable = seed::verify(&input, role)?;
    let path = root.join(role.archive_name());
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)?
        .as_nanos();
    let tag = format!("localhost/depot-i0-{part}:{}-{stamp}", process::id());
    let layer = format!("sha256:{}", tool.sha256(&input)?);
    drop(File::create_new(&path)?);
    let host = platform()?;
    tags::require_free(Engine::Docker, &tag, checked)?;
    let docker_id = checked(
        docker()
            .args(["import", "--change"])
            .arg(format!("USER {USER}"))
            .arg("--change")
            .arg(format!("ENTRYPOINT [\"/{}\"]", role.executable()))
            .arg(&input)
            .arg(&tag),
    )?;
    let identity = Identity {
        tag,
        docker_id,
        role,
        layer,
    };
    identity.config_digest()?;
    let (tar_digest, footprint) = tags::with_verified(
        Engine::Docker,
        &identity,
        &identity.docker_id,
        host,
        checked,
        |_| {
            checked(
                docker()
                    .args(["image", "save", "--output"])
                    .arg(&path)
                    .arg(&identity.tag),
            )?;
            let tar_digest = tool.sha256(&path)?;
            let footprint = verify_archive(&identity, &path, &input, executable, tool)?;
            Ok((tar_digest, footprint))
        },
    )?;
    Ok(Archive {
        path,
        identity,
        tar_digest,
        binary_digest,
        embedded,
        footprint,
    })
}

fn verify_archive(
    identity: &Identity,
    path: &Path,
    input: &Path,
    executable: u64,
    tool: &Tool,
) -> CheckResult<Footprint> {
    require_archive(path)?;
    let manifest = read_member(path, Members::MANIFEST)?;
    let members = identity.members(str::from_utf8(&manifest)?)?;
    let listing = with_tar_output(path, &["--list", "--ignore-zeros"], &[], bounded_member)?;
    let config = read_member(path, &members.config)?;
    let digest = tool.hash_bytes(&config)?;
    if digest != identity::blob_digest(&members.config)? {
        return Err("saved image configuration digest mismatch".into());
    }
    let timestamp = identity.check_config(&config, platform()?)?;
    let seed = File::open(input)?;
    let sizes = layout::Sizes {
        config: u64::try_from(config.len())?,
        layer: seed.metadata()?.len(),
    };
    let manifest = layout::verify(
        path,
        identity,
        &members,
        str::from_utf8(&listing)?,
        sizes,
        tool,
    )?;
    seed::compare_member(path, &members.layer, seed)?;
    Ok(Footprint {
        executable,
        blobs: sizes,
        manifest,
        timestamp,
    })
}

fn read_member(path: &Path, member: &str) -> CheckResult<Vec<u8>> {
    with_tar_output(
        path,
        &["--extract", "--to-stdout", "--ignore-zeros"],
        &[member],
        bounded_member,
    )
}

fn with_tar_output<T>(
    path: &Path,
    options: &[&str],
    members: &[&str],
    read: impl FnOnce(ChildStdout) -> CheckResult<T>,
) -> CheckResult<T> {
    let mut child = Command::new("tar")
        .env("LC_ALL", "C")
        .env_remove("TAR_OPTIONS")
        .args(options)
        .arg("--file")
        .arg(path)
        .arg("--")
        .args(members)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let result = child
        .stdout
        .take()
        .ok_or_else(|| "missing tar output".into())
        .and_then(read);
    let status = child.wait()?;
    if !status.success() {
        return Err(format!("cannot inspect trial archive: {status}").into());
    }
    result
}

fn bounded_member(input: impl Read) -> CheckResult<Vec<u8>> {
    let mut bytes = Vec::new();
    let size = input.take(MAX_MEMBER_BYTES + 1).read_to_end(&mut bytes)?;
    if !(1..=MAX_MEMBER_BYTES).contains(&u64::try_from(size)?) {
        return Err("expected a bounded image metadata member".into());
    }
    Ok(bytes)
}
