// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Cross-check the OCI and legacy views of one locally exported Docker image.

use std::path::Path;

use serde::Serialize;

use super::identity::{BLOBS, Identity, Members, blob_digest};
use super::{Tool, platform, read_member};
use crate::CheckResult;

const INDEX: &str = "index.json";
const LAYOUT: &str = "oci-layout";
const REPOSITORIES: &str = "repositories";
const SCHEMA: u8 = 2;
const MANIFEST_TYPE: &str = "application/vnd.oci.image.manifest.v1+json";

/// Recreate Docker 28.0.4's metadata from the verified seed and configuration.
pub(super) fn verify(
    path: &Path,
    identity: &Identity,
    members: &Members,
    listing: &str,
    sizes: Sizes,
    tool: &Tool,
) -> CheckResult<u64> {
    let manifest = expected_manifest(members, sizes)?;
    let digest = tool.hash_bytes(&manifest)?;
    let name = format!("{BLOBS}{digest}");
    let legacy = legacy_digest(members, &name, listing)?;
    check_metadata(identity, &name, &manifest, |member| {
        read_member(path, member)
    })?;
    let bytes = read_member(path, &format!("{BLOBS}{legacy}"))?;
    if tool.hash_bytes(&bytes)? != legacy {
        return Err("legacy configuration digest mismatch".into());
    }
    identity.check_legacy(&bytes, platform()?)?;
    Ok(u64::try_from(manifest.len())?)
}

pub(super) fn check_metadata(
    identity: &Identity,
    name: &str,
    manifest: &[u8],
    read: impl Fn(&str) -> CheckResult<Vec<u8>>,
) -> CheckResult {
    let (index, repositories) = expected_references(identity, blob_digest(name)?, manifest.len())?;
    for (member, expected) in [
        (LAYOUT, br#"{"imageLayoutVersion": "1.0.0"}"#.as_slice()),
        (INDEX, &index),
        (REPOSITORIES, &repositories),
        (name, manifest),
    ] {
        if read(member)? != expected {
            return Err(format!("unexpected saved image metadata in {member}").into());
        }
    }
    Ok(())
}

/// Returns the only remaining blob after accounting for the two image views.
pub(super) fn legacy_digest<'a>(
    members: &Members,
    manifest: &str,
    listing: &'a str,
) -> CheckResult<&'a str> {
    let expected = [
        "blobs/",
        BLOBS,
        LAYOUT,
        INDEX,
        REPOSITORIES,
        Members::MANIFEST,
        &members.config,
        &members.layer,
        manifest,
    ];
    let lines = listing.split_terminator('\n');
    if !listing.ends_with('\n')
        || lines.clone().count() != expected.len() + 1
        || expected
            .iter()
            .any(|&name| lines.clone().filter(|&line| line == name).count() != 1)
    {
        return Err("incomplete or duplicated saved image members".into());
    }
    let mut remaining = lines.filter(|line| !expected.contains(line));
    let digest = blob_digest(
        remaining
            .next()
            .ok_or("missing legacy configuration blob")?,
    )?;
    if remaining.next().is_some() {
        return Err("ambiguous saved image metadata".into());
    }
    Ok(digest)
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Sizes {
    pub(super) config: u64,
    pub(super) layer: u64,
}

pub(super) fn expected_manifest(members: &Members, sizes: Sizes) -> CheckResult<Vec<u8>> {
    let blob = |name: &str, media_type, size| -> CheckResult<Descriptor<'static>> {
        let digest = blob_digest(name)?;
        Ok(Descriptor {
            media_type,
            digest: format!("sha256:{digest}"),
            size,
            annotations: None,
        })
    };
    Ok(serde_json::to_vec(&Manifest {
        schema_version: SCHEMA,
        media_type: MANIFEST_TYPE,
        config: blob(
            &members.config,
            "application/vnd.oci.image.config.v1+json",
            sizes.config,
        )?,
        layers: [blob(
            &members.layer,
            "application/vnd.oci.image.layer.v1.tar",
            sizes.layer,
        )?],
    })?)
}

pub(super) fn expected_references(
    identity: &Identity,
    digest: &str,
    length: usize,
) -> CheckResult<(Vec<u8>, Vec<u8>)> {
    let (repo, tag) = identity.tag.rsplit_once(':').ok_or("missing local tag")?;
    let layer = identity
        .layer
        .strip_prefix("sha256:")
        .ok_or("expected SHA-256 layer")?;
    let index = serde_json::to_vec(&Index {
        schema_version: SCHEMA,
        media_type: "application/vnd.oci.image.index.v1+json",
        manifests: [Descriptor {
            media_type: MANIFEST_TYPE,
            digest: format!("sha256:{digest}"),
            size: u64::try_from(length)?,
            annotations: Some(Names {
                image: &identity.tag,
                tag,
            }),
        }],
    })?;
    let mut repositories = serde_json::to_vec(&serde_json::json!({repo: {tag: layer}}))?;
    repositories.push(b'\n');
    Ok((index, repositories))
}

// Field order is part of the local exporter's byte representation.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Manifest {
    schema_version: u8,
    media_type: &'static str,
    config: Descriptor<'static>,
    layers: [Descriptor<'static>; 1],
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Index<'a> {
    schema_version: u8,
    media_type: &'static str,
    manifests: [Descriptor<'a>; 1],
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Descriptor<'a> {
    media_type: &'static str,
    digest: String,
    size: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    annotations: Option<Names<'a>>,
}

#[derive(Serialize)]
struct Names<'a> {
    #[serde(rename = "io.containerd.image.name")]
    image: &'a str,
    #[serde(rename = "org.opencontainers.image.ref.name")]
    tag: &'a str,
}
