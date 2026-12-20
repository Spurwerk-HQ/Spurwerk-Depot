// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Identity checks for a locally saved, single-platform Docker archive.

use serde::Deserialize;

use super::Role;
use crate::CheckResult;

#[derive(Debug)]
pub(super) struct Identity {
    pub(super) tag: String,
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

    /// Names selected from the local Docker export for verification.
    pub(super) fn names(&self) -> [&str; 3] {
        [Self::MANIFEST, &self.config, &self.layer]
    }

    /// Requires one entry per selected name, in any archive order.
    pub(super) fn check_listing(&self, listing: &str) -> CheckResult {
        let expected = self.names();
        let lines = listing.split_terminator('\n');
        if !listing.ends_with('\n')
            || lines.clone().count() != expected.len()
            || expected
                .iter()
                .any(|&name| !lines.clone().any(|line| line == name))
        {
            return Err("missing or duplicate saved image member".into());
        }
        Ok(())
    }
}

impl Identity {
    /// Derives the uncompressed blob name from the digest of the local seed.
    fn layer_member(&self) -> CheckResult<String> {
        let digest = self
            .layer
            .strip_prefix("sha256:")
            .ok_or("unexpected layer algorithm")?;
        validate_digest(digest)?;
        Ok(format!("blobs/sha256/{digest}"))
    }

    /// Resolves only the expected local tag and its single uncompressed layer.
    pub(super) fn members(&self, manifest: &str) -> CheckResult<Members> {
        let [entry]: [Manifest; 1] = serde_json::from_str(manifest)?;
        let layer = self.layer_member()?;
        if entry.repo_tags[0] != self.tag || entry.layers[0] != layer {
            return Err("unexpected archive tag or layer reference".into());
        }
        let digest = config_digest(&entry.config)?;
        if self.layer.strip_prefix("sha256:") == Some(digest) {
            return Err("configuration and filesystem must have separate digests".into());
        }
        Ok(Members {
            config: entry.config,
            layer,
        })
    }

    pub(super) fn check_config(&self, bytes: &[u8], platform: &str) -> CheckResult {
        let config: Configuration = serde_json::from_slice(bytes)?;
        self.validate(&config, platform)
    }

    pub(super) fn check_image(
        &self,
        output: &str,
        platform: &str,
        expected_id: &str,
    ) -> CheckResult {
        let [image]: [Inspection; 1] = serde_json::from_str(output)?;
        if image.id != expected_id || image.repo_tags[0] != self.tag {
            return Err("unexpected local image ID or tag".into());
        }
        self.validate(&image.config, platform)
    }

    fn validate(&self, config: &Configuration, platform: &str) -> CheckResult {
        if config.os != "linux"
            || Some(config.architecture.as_str()) != platform.strip_prefix("linux/")
        {
            return Err("wrong native image platform".into());
        }
        if config.config.user != super::USER
            || config.config.entrypoint[0].strip_prefix('/') != Some(self.role.executable())
        {
            return Err("unexpected worker user or entry point".into());
        }
        if config.rootfs.kind != "layers" || config.rootfs.diff_ids[0] != self.layer {
            return Err("the image must contain only the original root filesystem".into());
        }
        Ok(())
    }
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

pub(super) fn config_digest(member: &str) -> CheckResult<&str> {
    let digest = member
        .strip_prefix("blobs/sha256/")
        .or_else(|| member.strip_suffix(".json"))
        .ok_or("unexpected config member path")?;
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
    repo_tags: [String; 1],
    #[serde(flatten)]
    config: Configuration,
}

#[derive(Deserialize)]
struct Configuration {
    #[serde(alias = "Architecture")]
    architecture: String,
    #[serde(alias = "Os")]
    os: String,
    #[serde(alias = "Config")]
    config: Startup,
    #[serde(alias = "RootFS")]
    rootfs: Root,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Startup {
    user: String,
    entrypoint: [String; 1],
}

#[derive(Deserialize)]
struct Root {
    #[serde(rename = "type", alias = "Type")]
    kind: String,
    #[serde(alias = "Layers")]
    diff_ids: [String; 1],
}
