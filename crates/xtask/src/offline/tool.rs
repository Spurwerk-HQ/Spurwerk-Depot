// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Disposable signer, verifier and digest processes for public synthetic data.

use std::fmt::Write as _;
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use spwk_depot_container_check::api as container_check;

use super::{checked, docker, finish, runner_temp};
use crate::CheckResult;

pub(super) const IMAGE: &str = include_str!("../../../postgres-check/postgres-image.txt");
const MAX_ARCHIVE_BYTES: u64 = 256 * 1024 * 1024;
const MAX_PUBLIC_BYTES: usize = 4096;
pub(super) const MAX_MEMBER_BYTES: u64 = 64 * 1024;
const PACKAGE_VERSION: &str = include_str!("../../../postgres-check/openssl-version.txt");

pub(super) struct Tool(String);

pub(super) fn isolated<T>(trial: impl FnOnce(&Tool) -> CheckResult<T>) -> CheckResult<T> {
    let tool = start_tool()?;
    let result = trial(&tool);
    finish(result, tool.stop())
}

fn start_tool() -> CheckResult<Tool> {
    let id = checked(&mut start_command())?;
    if id.len() != 64 || !id.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("expected a full signing container ID".into());
    }
    let tool = Tool(id);
    match tool.verify_packages() {
        Ok(()) => Ok(tool),
        Err(error) => finish(Err(error), tool.stop()),
    }
}

pub(super) fn start_command() -> Command {
    let mut command = docker();
    command.args([
        "run",
        "--pull=never",
        "--detach",
        "--rm",
        "--network=none",
        "--user=999:999",
        "--read-only",
        "--cap-drop=ALL",
        "--security-opt=no-new-privileges",
        "--memory=64m",
        "--memory-swap=64m",
        "--cpus=1",
        "--pids-limit=16",
        "--tmpfs",
        "/work:rw,noexec,nosuid,nodev,size=1m,uid=999,gid=999,mode=0700",
        "--tmpfs",
        "/var/lib/postgresql:ro,noexec,nosuid,nodev,size=1m",
    ]);
    container_check::clear_proxies(&mut command);
    command.args(["--entrypoint=sleep", IMAGE.trim(), "120"]);
    command
}

pub(super) fn approved_packages(status: &str, arch: &str) -> bool {
    let mut found = [false; 2];
    for record in status.split("\n\n") {
        let field = |key| record.lines().find_map(|line| line.strip_prefix(key));
        let index = match field("Package: ") {
            Some("openssl") => 0,
            Some("libssl3t64") => 1,
            _ => continue,
        };
        let Some(seen) = found.get_mut(index) else {
            return false;
        };
        if *seen
            || field("Version: ") != Some(PACKAGE_VERSION.trim())
            || field("Status: ") != Some("install ok installed")
            || field("Architecture: ") != Some(arch)
        {
            return false;
        }
        *seen = true;
    }
    found == [true, true]
}

pub(super) fn public_input(name: &str) -> bool {
    public_output(name) || matches!(name, "message" | "changedmessage" | "changedsignature")
}

pub(super) fn public_output(name: &str) -> bool {
    matches!(name, "public" | "signature")
}

impl Tool {
    fn verify_packages(&self) -> CheckResult {
        let path = runner_temp()?.join(format!("package-status-{}", self.0));
        if path.try_exists()? {
            return Err("package check requires a fresh file".into());
        }
        checked(
            docker()
                .args(["cp", &format!("{}:/var/lib/dpkg/status", self.0)])
                .arg(&path),
        )?;
        let status = finish(
            fs::read_to_string(&path).map_err(Into::into),
            fs::remove_file(&path).map_err(Into::into),
        )?;
        let arch = super::platform()?
            .strip_prefix("linux/")
            .ok_or("expected Linux")?;
        if !approved_packages(&status, arch) {
            return Err("unreviewed signing tool packages".into());
        }
        Ok(())
    }

    pub(super) fn command(&self) -> Command {
        let mut command = docker();
        command.args(["exec", "-i", &self.0, "/usr/bin/openssl"]);
        command
    }

    pub(super) fn stop(self) -> CheckResult {
        checked(docker().args(["stop", "--timeout", "3", &self.0]))?;
        Ok(())
    }

    pub(super) fn write(&self, name: &str, bytes: &[u8]) -> CheckResult {
        if !public_input(name) || !(1..=MAX_PUBLIC_BYTES).contains(&bytes.len()) {
            return Err("invalid public signing input".into());
        }
        let output = self.pipe(&["enc", "-none", "-out", &format!("/work/{name}")], bytes)?;
        if !output.is_empty() {
            return Err("unexpected output while staging a public file".into());
        }
        Ok(())
    }

    pub(super) fn read(&self, name: &str) -> CheckResult<Vec<u8>> {
        if !public_output(name) {
            return Err("only a public key or detached proof may leave the signer".into());
        }
        let output = self
            .command()
            .args(["enc", "-none", "-in", &format!("/work/{name}")])
            .output()?;
        if !output.status.success() || !(1..=MAX_PUBLIC_BYTES).contains(&output.stdout.len()) {
            return Err("cannot read the public signing output".into());
        }
        Ok(output.stdout)
    }

    fn pipe(&self, args: &[&str], data: &[u8]) -> CheckResult<Vec<u8>> {
        let mut child = self
            .command()
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let sent = child
            .stdin
            .take()
            .ok_or_else(|| std::io::Error::other("missing input pipe"))
            .and_then(|mut stream| stream.write_all(data));
        let output = child.wait_with_output()?;
        sent?;
        if !output.status.success() {
            return Err("isolated OpenSSL command failed".into());
        }
        Ok(output.stdout)
    }

    pub(super) fn sha256(&self, path: &Path) -> CheckResult<String> {
        require_archive(path)?;
        let output = self
            .command()
            .args(["dgst", "-sha256", "-binary"])
            .stdin(File::open(path)?)
            .output()?;
        if !output.status.success() {
            return Err("archive hashing failed".into());
        }
        digest(&output.stdout)
    }

    pub(super) fn hash_bytes(&self, data: &[u8]) -> CheckResult<String> {
        if !(1..=MAX_MEMBER_BYTES).contains(&u64::try_from(data.len())?) {
            return Err("expected bounded image metadata".into());
        }
        digest(&self.pipe(&["dgst", "-sha256", "-binary"], data)?)
    }
}

pub(super) fn require_archive(path: &Path) -> CheckResult {
    let metadata = path.symlink_metadata()?;
    if !metadata.is_file() || !(1..=MAX_ARCHIVE_BYTES).contains(&metadata.len()) {
        return Err("expected a bounded synthetic archive".into());
    }
    Ok(())
}

fn digest(bytes: &[u8]) -> CheckResult<String> {
    if bytes.len() != 32 {
        return Err("expected a SHA-256 digest".into());
    }
    let mut hex = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(hex, "{byte:02x}")?;
    }
    Ok(hex)
}
