// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Identity checks for a locally saved, single-platform Docker archive.

use std::num::NonZeroU64;

use serde::Deserialize;

use super::Role;
use crate::CheckResult;

pub(super) const BLOBS: &str = "blobs/sha256/";

#[derive(Debug)]
pub(super) struct Identity {
    pub(super) tag: String,
    pub(super) docker_id: String,
    pub(super) role: Role,
    pub(super) layer: String,
}

/// Distinct validated members of a single-platform image.
pub(super) struct Members {
    pub(super) config: String,
    pub(super) layer: String,
}

impl Members {
    pub(super) const MANIFEST: &str = "manifest.json";
}

impl Identity {
    /// Returns the validated digest of the single uncompressed layer.
    pub(super) fn layer_digest(&self) -> CheckResult<&str> {
        sha256_digest(&self.layer)
    }

    /// Returns the configuration digest of the original Docker import.
    pub(super) fn config_digest(&self) -> CheckResult<&str> {
        sha256_digest(&self.docker_id)
    }

    /// Resolves only the expected local tag and its single uncompressed layer.
    pub(super) fn members(&self, manifest: &str) -> CheckResult<Members> {
        let [entry]: [Manifest; 1] = serde_json::from_str(manifest)?;
        let layer_digest = self.layer_digest()?;
        let layer = format!("{BLOBS}{layer_digest}");
        if entry.repo_tags[0] != self.tag || entry.layers[0] != layer {
            return Err("unexpected archive tag or layer reference".into());
        }
        let digest = blob_digest(&entry.config)?;
        if digest != self.config_digest()? {
            return Err("saved configuration differs from the imported image ID".into());
        }
        if digest == layer_digest {
            return Err("configuration and filesystem must have separate digests".into());
        }
        Ok(Members {
            config: entry.config,
            layer,
        })
    }

    /// Returns the byte length of one of the two identical import timestamps.
    pub(super) fn check_config(&self, bytes: &[u8], platform: &str) -> CheckResult<usize> {
        let saved: SavedImport = serde_json::from_slice(bytes)?;
        self.validate(&saved.config, platform)?;
        let [entry] = saved.history;
        if saved.created.is_empty() || entry.created != saved.created {
            return Err("expected matching creation times for the imported layer".into());
        }
        Ok(saved.created.len())
    }

    pub(super) fn check_image(
        &self,
        output: &str,
        platform: &str,
        expected_id: &str,
    ) -> CheckResult<Option<NonZeroU64>> {
        let [image]: [Inspection; 1] = serde_json::from_str(output)?;
        if image.id != expected_id || image.repo_tags[0] != self.tag {
            return Err("unexpected local image ID or tag".into());
        }
        self.validate(&image.config, platform)?;
        Ok(image.size.as_u64().and_then(NonZeroU64::new))
    }

    pub(super) fn check_legacy(&self, bytes: &[u8], platform: &str) -> CheckResult {
        let config: Legacy = serde_json::from_slice(bytes)?;
        validate_digest(&config.id)?;
        self.validate_start(&config.start, platform)
    }

    fn validate(&self, config: &Configuration, platform: &str) -> CheckResult {
        self.validate_start(&config.start, platform)?;
        if config.rootfs.kind != "layers" || config.rootfs.diff_ids[0] != self.layer {
            return Err("the image must contain only the original root filesystem".into());
        }
        Ok(())
    }

    fn validate_start(&self, config: &Launch, platform: &str) -> CheckResult {
        if config.os != "linux"
            || Some(config.architecture.as_str()) != platform.strip_prefix("linux/")
        {
            return Err("wrong native image platform".into());
        }
        if !config
            .config
            .matches(super::USER, Some(self.role.executable()))
            || config
                .container_config
                .as_ref()
                .is_some_and(|extra| !extra.matches("", None))
        {
            return Err("unexpected image startup settings".into());
        }
        Ok(())
    }
}

pub(in crate::offline) fn sha256_digest(id: &str) -> CheckResult<&str> {
    let digest = id.strip_prefix("sha256:").ok_or("expected SHA-256 ID")?;
    validate_digest(digest)?;
    Ok(digest)
}

pub(super) fn validate_digest(hash: &str) -> CheckResult {
    if hash.len() != 64
        || !hash
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
    {
        return Err("expected a full lower-case SHA-256 digest".into());
    }
    Ok(())
}

pub(super) fn blob_digest(member: &str) -> CheckResult<&str> {
    let digest = member
        .strip_prefix(BLOBS)
        .ok_or("unexpected image blob path")?;
    validate_digest(digest)?;
    Ok(digest)
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Manifest {
    config: String,
    repo_tags: [String; 1],
    layers: [String; 1],
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Inspection {
    id: String,
    // Invalid size evidence must not prevent a separate ownership check during cleanup.
    #[serde(default)]
    size: serde_json::Value,
    repo_tags: [String; 1],
    #[serde(flatten)]
    config: Configuration,
}

#[derive(Deserialize)]
struct SavedImport {
    created: String,
    history: [HistoryEntry; 1],
    #[serde(flatten)]
    config: Configuration,
}

#[derive(Deserialize)]
struct HistoryEntry {
    created: String,
}

#[derive(Deserialize)]
struct Configuration {
    #[serde(flatten)]
    start: Launch,
    #[serde(alias = "RootFS")]
    rootfs: Root,
}

#[derive(Deserialize)]
struct Legacy {
    id: String,
    #[serde(flatten)]
    start: Launch,
}

#[derive(Deserialize)]
struct Launch {
    #[serde(alias = "Architecture")]
    architecture: String,
    #[serde(alias = "Os")]
    os: String,
    #[serde(alias = "Config")]
    config: Startup,
    #[serde(alias = "ContainerConfig")]
    container_config: Option<Startup>,
    // Podman projects the effective health check outside Config.
    #[serde(rename = "Healthcheck", alias = "HealthCheck")]
    _healthcheck: Option<()>,
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "PascalCase")]
struct Startup {
    user: String,
    entrypoint: Option<Vec<String>>,
    hostname: String,
    domainname: String,
    image: String,
    working_dir: String,
    #[serde(rename = "AttachStdin")]
    _attach_stdin: Disabled,
    #[serde(rename = "AttachStdout")]
    _attach_stdout: Disabled,
    #[serde(rename = "AttachStderr")]
    _attach_stderr: Disabled,
    #[serde(rename = "Tty")]
    _tty: Disabled,
    #[serde(rename = "OpenStdin")]
    _open_stdin: Disabled,
    #[serde(rename = "StdinOnce")]
    _stdin_once: Disabled,
    #[serde(rename = "Env")]
    _env: Option<[(); 0]>,
    #[serde(rename = "Cmd")]
    _cmd: Option<[(); 0]>,
    #[serde(rename = "OnBuild")]
    _on_build: Option<[(); 0]>,
    #[serde(rename = "Volumes")]
    _volumes: Option<EmptyMap>,
    #[serde(rename = "Labels")]
    _labels: Option<EmptyMap>,
}

impl Startup {
    fn matches(&self, user: &str, program: Option<&str>) -> bool {
        let arguments = self.entrypoint.as_deref().unwrap_or_default();
        let correct_program = match (arguments, program) {
            ([], None) => true,
            ([path], Some(expected)) => path.strip_prefix('/') == Some(expected),
            _ => false,
        };
        correct_program
            && self.user == user
            && self.hostname.is_empty()
            && self.domainname.is_empty()
            && self.image.is_empty()
            && self.working_dir.is_empty()
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EmptyMap {}

#[derive(Default, Deserialize)]
#[serde(try_from = "bool")]
struct Disabled;

impl TryFrom<bool> for Disabled {
    type Error = &'static str;

    fn try_from(enabled: bool) -> Result<Self, Self::Error> {
        if enabled {
            return Err("unexpected interactive image setting");
        }
        Ok(Self)
    }
}

#[derive(Deserialize)]
struct Root {
    #[serde(rename = "type", alias = "Type")]
    kind: String,
    #[serde(alias = "Layers")]
    diff_ids: [String; 1],
}
