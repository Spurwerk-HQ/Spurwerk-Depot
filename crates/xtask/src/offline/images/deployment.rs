// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Build evidence for the two native scratch images.

#[cfg(test)]
mod tests;

use std::fmt::Write as _;
use std::fs::File;
use std::io::{Read, Write as _};
use std::path::Path;

use serde_json::{Value, json};

use super::bill::bill_name;
use super::{Archive, Role, Tool, bounded_member, validate_id};
use crate::CheckResult;
use crate::offline::{finish, platform, tool, verify_inventory};
use crate::sbom;

pub(in crate::offline) const NAME: &str = "depot-i0-native.cdx.json";

struct Materials<'a> {
    role: Role,
    archive: &'a str,
    config: &'a str,
    layer: &'a str,
    binary: &'a str,
    embedded: &'a [Value],
    build: String,
}

impl Archive {
    fn observe<'a>(
        &'a self,
        listing: &mut String,
        source: &Path,
        host: &str,
        tool: &Tool,
    ) -> CheckResult<Materials<'a>> {
        let role = self.identity.role;
        let name = role.archive_name();
        if self.path.file_name() != Some(name.as_ref())
            || tool.sha256(&self.path)? != self.tar_digest
            || tool.sha256(&role.binary_path())? != self.binary_digest
        {
            return Err("native archive or executable changed after preparation".into());
        }
        let config = self.identity.config_digest()?;
        let length = self.path.metadata()?.len();
        writeln!(listing, "{name}\t{length}\t{}\t{}", self.tar_digest, config)?;
        Ok(Materials {
            role,
            archive: &self.tar_digest,
            config,
            layer: self.identity.layer_digest()?,
            binary: &self.binary_digest,
            embedded: &self.embedded,
            build: self.append_bill(listing, source, host, tool)?,
        })
    }
}

pub(super) fn hashes(digest: &str) -> CheckResult<Value> {
    validate_id(digest)?;
    Ok(json!([{"alg": "SHA-256", "content": digest}]))
}

impl Materials<'_> {
    fn component(&self, host: &str) -> CheckResult<Value> {
        let mut application = json!({
            "type": "application",
            "name": self.role.executable(),
            "hashes": hashes(self.binary)?,
            "externalReferences": [{
                "type": "bom",
                "url": bill_name(self.role, host)?,
                "hashes": hashes(&self.build)?
            }]
        });
        if !self.embedded.is_empty() {
            application
                .as_object_mut()
                .ok_or("expected an application component")?
                .insert("components".into(), json!(self.embedded));
        }
        Ok(json!({
            "type": "container",
            "name": self.role.archive_name(),
            "hashes": hashes(self.archive)?,
            "properties": [{"name": "spurwerk:platform", "value": host}],
            "components": [
                {
                    "type": "file",
                    "name": format!("{}{}", super::identity::BLOBS, self.config),
                    "hashes": hashes(self.config)?
                },
                {
                    "type": "file",
                    "name": format!("{}{}", super::identity::BLOBS, self.layer),
                    "hashes": hashes(self.layer)?,
                    "components": [application]
                }
            ]
        }))
    }
}

fn generate([gallery, worker]: &[Materials<'_>; 2], host: &str) -> CheckResult<Vec<u8>> {
    if !matches!((gallery.role, worker.role), (Role::Gallery, Role::Preview)) {
        return Err("expected the gallery followed by the preview probe".into());
    }
    let metadata = json!({"lifecycles": [{"name": "i0-native-deployment"}]});
    let components = [&gallery.component(host)?, &worker.component(host)?];
    Ok(serde_json::to_vec(&sbom::document(metadata, &components))?)
}

fn require_match(expected: &[u8], input: impl Read) -> CheckResult {
    verify_inventory(expected, &bounded_member(input)?)
}

/// One pair of role digests for each material in the native inventory.
pub(in crate::offline) const PAIRS: usize = 5;

fn swapped_documents<'a>(
    inputs: &mut [Materials<'a>; 2],
    host: &str,
    original: &[u8],
) -> CheckResult<[Vec<u8>; PAIRS]> {
    let mut substitute =
        |swap: fn(&mut Materials<'a>, &mut Materials<'a>)| -> CheckResult<Vec<u8>> {
            let [gallery, worker] = inputs;
            swap(gallery, worker);
            let document = generate(inputs, host);
            let [gallery, worker] = inputs;
            swap(gallery, worker);
            let document = document?;
            if document.len() != original.len() || document == original {
                return Err("expected a distinct equal-length deployment inventory".into());
            }
            Ok(document)
        };
    Ok([
        substitute(|a, b| std::mem::swap(&mut a.archive, &mut b.archive))?,
        substitute(|a, b| std::mem::swap(&mut a.config, &mut b.config))?,
        substitute(|a, b| std::mem::swap(&mut a.layer, &mut b.layer))?,
        substitute(|a, b| std::mem::swap(&mut a.binary, &mut b.binary))?,
        substitute(|a, b| std::mem::swap(&mut a.build, &mut b.build))?,
    ])
}

fn listing_for(mut prefix: String, document: &[u8], tool: &Tool) -> CheckResult<Vec<u8>> {
    let hash = tool.hash_bytes(document)?;
    writeln!(prefix, "{NAME}\t{}\t{hash}", document.len())?;
    Ok(prefix.into_bytes())
}

fn check_file(source: &Path, document: &[u8]) -> CheckResult {
    let path = source.join(NAME);
    if !path.symlink_metadata()?.is_file() {
        return Err("expected a regular deployment inventory".into());
    }
    require_match(document, File::open(path)?)
}

fn with_checked_file(
    source: &Path,
    document: &[u8],
    install: impl FnOnce() -> CheckResult,
) -> CheckResult {
    let path = source.join(NAME);
    let mut file = File::create_new(&path)?;
    let result = file.write_all(document);
    drop(file);
    let trial = result
        .map_err(Into::into)
        .and_then(|()| check_file(source, document))
        .and_then(|()| install());
    finish(trial, std::fs::remove_file(path).map_err(Into::into))
}

/// Measures both native images and their build inventories together.
pub(in crate::offline) struct Inventory<'a> {
    prefix: String,
    inputs: [Materials<'a>; 2],
    host: &'static str,
}

impl<'a> Inventory<'a> {
    /// Reconstructs the deployment inventory from the checked installation inputs.
    pub(in crate::offline) fn capture(
        [gallery, worker]: &'a [Archive; 2],
        source: &Path,
        tool: &Tool,
    ) -> CheckResult<Self> {
        let host = platform()?;
        let mut prefix = format!("Depot I0\t{host}\t{}\n", tool::IMAGE.trim());
        let inputs = [
            gallery.observe(&mut prefix, source, host, tool)?,
            worker.observe(&mut prefix, source, host, tool)?,
        ];
        Ok(Self {
            prefix,
            inputs,
            host,
        })
    }

    /// Writes only the genuine inventory and keeps the substitutions in memory.
    pub(in crate::offline) fn with_file(
        mut self,
        source: &Path,
        tool: &Tool,
        install: impl FnOnce(&[u8], &[Vec<u8>]) -> CheckResult,
    ) -> CheckResult {
        let document = generate(&self.inputs, self.host)?;
        let mut controls = Vec::with_capacity(PAIRS);
        for swapped in swapped_documents(&mut self.inputs, self.host, &document)? {
            controls.push(listing_for(self.prefix.clone(), &swapped, tool)?);
        }
        with_checked_file(source, &document, || {
            let listing = listing_for(self.prefix, &document, tool)?;
            install(&listing, &controls)
        })
    }

    /// Adds the size and digest to the signed listing after a bounded comparison.
    pub(in crate::offline) fn checked_listing(
        self,
        source: &Path,
        tool: &Tool,
    ) -> CheckResult<Vec<u8>> {
        let document = generate(&self.inputs, self.host)?;
        check_file(source, &document)?;
        listing_for(self.prefix, &document, tool)
    }
}
