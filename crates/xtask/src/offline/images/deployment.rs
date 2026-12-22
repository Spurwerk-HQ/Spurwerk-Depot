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
        let length = self.path.metadata()?.len();
        writeln!(
            listing,
            "{name}\t{length}\t{}\t{}",
            self.tar_digest, self.config
        )?;
        Ok(Materials {
            role,
            archive: &self.tar_digest,
            config: &self.config,
            layer: self.identity.layer_digest()?,
            binary: &self.binary_digest,
            build: self.append_bill(listing, source, host, tool)?,
        })
    }
}

fn hashes(digest: &str) -> CheckResult<Value> {
    validate_id(digest)?;
    Ok(json!([{"alg": "SHA-256", "content": digest}]))
}

impl Materials<'_> {
    fn component(&self, host: &str) -> CheckResult<Value> {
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
                    "components": [{
                        "type": "application",
                        "name": self.role.executable(),
                        "hashes": hashes(self.binary)?,
                        "externalReferences": [{
                            "type": "bom",
                            "url": bill_name(self.role, host)?,
                            "hashes": hashes(&self.build)?
                        }]
                    }]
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

/// Measures both native images and their build inventories together.
pub(in crate::offline) struct Inventory {
    listing: String,
    document: Vec<u8>,
}

impl Inventory {
    /// Reconstructs the deployment inventory from the checked installation inputs.
    pub(in crate::offline) fn capture(
        [gallery, worker]: &[Archive; 2],
        source: &Path,
        tool: &Tool,
    ) -> CheckResult<Self> {
        let host = platform()?;
        let mut listing = format!("Depot I0\t{host}\t{}\n", tool::IMAGE.trim());
        let inputs = [
            gallery.observe(&mut listing, source, host, tool)?,
            worker.observe(&mut listing, source, host, tool)?,
        ];
        Ok(Self {
            listing,
            document: generate(&inputs, host)?,
        })
    }

    /// Keeps the deployment inventory beside the two referenced build inventories.
    pub(in crate::offline) fn with_file(
        self,
        source: &Path,
        tool: &Tool,
        install: impl FnOnce(&[u8]) -> CheckResult,
    ) -> CheckResult {
        let path = source.join(NAME);
        let mut file = File::create_new(&path)?;
        let result = file.write_all(&self.document);
        drop(file);
        let trial = result
            .map_err(Into::into)
            .and_then(|()| self.checked_listing(source, tool))
            .and_then(|listing| install(&listing));
        finish(trial, std::fs::remove_file(path).map_err(Into::into))
    }

    /// Adds the size and digest to the signed listing after a bounded comparison.
    pub(in crate::offline) fn checked_listing(
        mut self,
        source: &Path,
        tool: &Tool,
    ) -> CheckResult<Vec<u8>> {
        let path = source.join(NAME);
        if !path.symlink_metadata()?.is_file() {
            return Err("expected a regular deployment inventory".into());
        }
        require_match(&self.document, File::open(path)?)?;
        let hash = tool.hash_bytes(&self.document)?;
        writeln!(self.listing, "{NAME}\t{}\t{hash}", self.document.len())?;
        Ok(self.listing.into_bytes())
    }
}
