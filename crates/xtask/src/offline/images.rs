// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Round-trip individual native scratch images through a signed archive trial.

pub(super) mod bill;
pub(super) mod deployment;
mod identity;
mod layout;
mod run;
mod seed;
#[cfg(test)]
mod tests;

use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{self, ChildStdout, Command, Stdio};
use std::time::SystemTime;

use identity::{Identity, Members};

use super::tool::{MAX_MEMBER_BYTES, require_archive};
use super::{Engine, Tool, TrialImage, checked, container, docker, platform};
use crate::CheckResult;

pub(super) fn validate_id(value: &str) -> CheckResult {
    identity::validate_digest(value)
}

pub(super) const USER: &str = "65532:65532";

#[derive(Clone, Copy, Debug)]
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

    fn archive_name(self) -> String {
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
    docker_id: String,
    config: String,
    tar_digest: String,
    binary_digest: String,
}

impl Archive {
    fn image_id(&self, engine: Engine) -> &str {
        match engine {
            Engine::Docker => &self.docker_id,
            Engine::Podman => &self.config,
        }
    }
}

impl TrialImage for Archive {
    fn with_stopped(&self, engine: Engine, next: impl FnOnce(&str) -> CheckResult) -> CheckResult {
        with_new_tag(engine, &self.identity.tag, || {
            checked(engine.command().args(["load", "--input"]).arg(&self.path))?;
            let image = self.image_id(engine);
            inspect(engine, &self.identity, image)?;
            let (profile, launch) = run::launch(self.identity.role);
            container::with_stopped(engine, launch, image, profile, next)
        })
    }

    fn start(&self, engine: Engine, id: &str) -> CheckResult {
        run::exercise(engine, self.identity.role, self.image_id(engine), id)
    }
}

/// Saves one new, named image in a private trial directory.
pub(super) fn save(root: &Path, role: Role, tool: &Tool) -> CheckResult<Archive> {
    let part = role.name();
    let input = root.join(format!("{part}.tar"));
    let binary_digest = tool.sha256(&role.binary_path())?;
    seed::verify(&input, role)?;
    let path = root.join(role.archive_name());
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)?
        .as_nanos();
    let tag = format!("localhost/depot-i0-{part}:{}-{stamp}", process::id());
    let layer = format!("sha256:{}", tool.sha256(&input)?);
    let identity = Identity { tag, role, layer };
    drop(File::create_new(&path)?);
    let (docker_id, config, tar_digest) = with_new_tag(Engine::Docker, &identity.tag, || {
        let id = checked(
            docker()
                .args(["import", "--change"])
                .arg(format!("USER {USER}"))
                .arg("--change")
                .arg(format!("ENTRYPOINT [\"/{}\"]", role.executable()))
                .arg(&input)
                .arg(&identity.tag),
        )?;
        validate_id(
            id.strip_prefix("sha256:")
                .ok_or("missing Docker image digest")?,
        )?;
        inspect(Engine::Docker, &identity, &id)?;
        checked(
            docker()
                .args(["image", "save", "--output"])
                .arg(&path)
                .arg(&identity.tag),
        )?;
        let tar_digest = tool.sha256(&path)?;
        let config = verify_archive(&identity, &path, &input, tool)?;
        Ok((id, config, tar_digest))
    })?;
    Ok(Archive {
        path,
        identity,
        docker_id,
        config,
        tar_digest,
        binary_digest,
    })
}

fn inspect(engine: Engine, identity: &Identity, id: &str) -> CheckResult {
    let json = checked(engine.command().args(["image", "inspect", &identity.tag]))?;
    identity.check_image(&json, platform()?, id)
}

fn verify_archive(
    identity: &Identity,
    path: &Path,
    input: &Path,
    tool: &Tool,
) -> CheckResult<String> {
    require_archive(path)?;
    let manifest = read_member(path, Members::MANIFEST)?;
    let members = identity.members(str::from_utf8(&manifest)?)?;
    let listing = with_tar_output(path, &["--list", "--ignore-zeros"], &[], bounded_member)?;
    let config = read_member(path, &members.config)?;
    let digest = tool.hash_bytes(&config)?;
    if digest != identity::blob_digest(&members.config)? {
        return Err("saved image configuration digest mismatch".into());
    }
    identity.check_config(&config, platform()?)?;
    let seed = File::open(input)?;
    let sizes = layout::Sizes {
        config: u64::try_from(config.len())?,
        layer: seed.metadata()?.len(),
    };
    layout::verify(
        path,
        identity,
        &members,
        str::from_utf8(&listing)?,
        sizes,
        tool,
    )?;
    seed::compare_member(path, &members.layer, seed)?;
    Ok(digest)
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

fn tag_exists(engine: Engine, tag: &str) -> CheckResult<bool> {
    let found = checked(
        engine
            .command()
            .args(["image", "ls", "--all", "--quiet", "--filter"])
            .arg(format!("reference={tag}")),
    )?;
    Ok(!found.is_empty())
}

fn remove_tag(engine: Engine, tag: &str) -> CheckResult {
    if tag_exists(engine, tag)? {
        checked(engine.command().args(["rmi", "--no-prune", tag]))?;
        if tag_exists(engine, tag)? {
            return Err(format!("{engine:?} retained the test tag {tag}").into());
        }
    }
    Ok(())
}

fn with_new_tag<T>(
    engine: Engine,
    tag: &str,
    operation: impl FnOnce() -> CheckResult<T>,
) -> CheckResult<T> {
    if tag_exists(engine, tag)? {
        return Err(format!("refusing to replace {tag}").into());
    }
    super::finish(operation(), remove_tag(engine, tag))
}
