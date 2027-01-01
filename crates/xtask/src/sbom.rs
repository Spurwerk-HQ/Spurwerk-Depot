// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Locked Cargo graph and shared `CycloneDX` output.

mod lockfile;
pub(super) mod probe;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::Stdio;

use serde::Deserialize;
use serde_json::{Value, json};

use super::CheckResult;

const REGISTRY: &str = "registry+https://github.com/rust-lang/crates.io-index";

#[derive(Deserialize)]
struct Metadata {
    version: u32,
    target_directory: PathBuf,
    packages: Vec<Package>,
    workspace_members: BTreeSet<String>,
    resolve: Resolution,
}

#[derive(Deserialize)]
struct Package {
    id: String,
    name: String,
    version: String,
    source: Option<String>,
    license: String,
    targets: Vec<Target>,
}

#[derive(Deserialize)]
struct Target {
    kind: Vec<String>,
}

#[derive(Deserialize)]
struct Resolution {
    nodes: Vec<Node>,
}

#[derive(Deserialize)]
struct Node {
    id: String,
    deps: Vec<Edge>,
}

#[derive(Deserialize)]
struct Edge {
    pkg: String,
}

pub(super) fn check_repeatability() -> CheckResult {
    let mut first = Vec::new();
    let mut second = Vec::new();
    write(&mut first, None)?;
    write(&mut second, None)?;
    if first.is_empty() || first != second {
        return Err("expected two identical, non-empty Cargo inventories".into());
    }
    Ok(())
}

pub(super) fn write(writer: &mut impl Write, probe: Option<probe::Probe>) -> CheckResult {
    let locked = fs::read_to_string("Cargo.lock")?;
    let output = super::cargo()
        .args(["metadata", "--locked", "--offline", "--format-version", "1"])
        .stderr(Stdio::inherit())
        .output()?;
    if !output.status.success() {
        return Err("Cargo failed to resolve the locked package graph".into());
    }
    let build = probe.map(probe::Probe::build).transpose()?;
    if fs::read_to_string("Cargo.lock")? != locked {
        return Err("Cargo.lock changed while resolving the graph".into());
    }
    generate(&output.stdout, &locked, build.as_ref(), writer)
}

fn generate(
    input: &[u8],
    locked: &str,
    build: Option<&probe::Build>,
    writer: &mut impl Write,
) -> CheckResult {
    let metadata: Metadata = serde_json::from_slice(input)?;
    if metadata.version != 1 || metadata.workspace_members.is_empty() {
        return Err("expected Cargo metadata format 1 with workspace members".into());
    }
    let archives = lockfile::archives(locked)?;
    let mut components = BTreeMap::new();
    for package in &metadata.packages {
        let (reference, component) = package.describe(&metadata.workspace_members, &archives)?;
        if components
            .insert(reference, (package.id.as_str(), component))
            .is_some()
        {
            return Err("ambiguous Cargo package identity".into());
        }
    }
    let mut references = BTreeMap::new();
    for (reference, (id, _)) in &components {
        if references.insert(*id, reference.as_str()).is_some() {
            return Err("duplicate Cargo package ID".into());
        }
    }
    if !metadata
        .workspace_members
        .iter()
        .all(|id| references.contains_key(id.as_str()))
    {
        return Err("unknown workspace member".into());
    }
    let graph = metadata.resolve.dependencies(&references)?;
    if let Some(observed) = build {
        return observed.write(writer, &metadata.target_directory, &components, &graph);
    }
    let entries: Vec<_> = components
        .values()
        .map(|(_, component)| component)
        .collect();
    write_inventory(writer, Lifecycle::PreBuild, &entries, &graph)
}

/// Capture context for the Cargo graph or the synthetic deployment.
#[derive(Clone, Copy)]
pub(super) enum Lifecycle {
    PreBuild,
    SyntheticDeployment,
}

/// Writes a compact `CycloneDX` graph with an explicit node for every leaf.
///
/// # Errors
/// Returns an error if serialisation or writing fails.
pub(super) fn write_inventory(
    writer: &mut impl Write,
    lifecycle: Lifecycle,
    components: &[&Value],
    graph: &BTreeMap<&str, BTreeSet<&str>>,
) -> CheckResult {
    let stage = match lifecycle {
        Lifecycle::PreBuild => json!({"phase": "pre-build"}),
        Lifecycle::SyntheticDeployment => json!({"name": "synthetic-deployment"}),
    };
    let dependencies: Vec<_> = graph
        .iter()
        .map(|(from, targets)| json!({"ref": from, "dependsOn": targets}))
        .collect();
    let mut bill = document(json!({"lifecycles": [stage]}), components);
    bill.insert("dependencies".into(), Value::Array(dependencies));
    serde_json::to_writer(writer, &bill)?;
    Ok(())
}

/// Builds the shared `CycloneDX` envelope for a measured set of components.
pub(super) fn document(metadata: Value, components: &[&Value]) -> serde_json::Map<String, Value> {
    serde_json::Map::from_iter([
        ("bomFormat".into(), json!("CycloneDX")),
        ("specVersion".into(), json!("1.7")),
        ("version".into(), json!(1)),
        ("metadata".into(), metadata),
        ("components".into(), json!(components)),
    ])
}

impl Resolution {
    fn dependencies<'a>(
        &self,
        references: &BTreeMap<&str, &'a str>,
    ) -> CheckResult<BTreeMap<&'a str, BTreeSet<&'a str>>> {
        let lookup = |id: &str| {
            references
                .get(id)
                .copied()
                .ok_or("unresolved Cargo dependency")
        };
        let mut graph = BTreeMap::new();
        for node in &self.nodes {
            let from = lookup(&node.id)?;
            let mut targets = BTreeSet::new();
            for edge in &node.deps {
                targets.insert(lookup(&edge.pkg)?);
            }
            if graph.insert(from, targets).is_some() {
                return Err("duplicate Cargo dependency node".into());
            }
        }
        if graph.len() != references.len() {
            return Err("missing Cargo dependency node".into());
        }
        Ok(graph)
    }
}

impl Package {
    fn describe(
        &self,
        members: &BTreeSet<String>,
        archives: &lockfile::Archives<'_>,
    ) -> CheckResult<(String, Value)> {
        if !valid_identifier(&self.name) || !valid_identifier(&self.version) {
            return Err("invalid package name or version".into());
        }
        let origin = match (self.source.as_deref(), members.contains(&self.id)) {
            (Some(REGISTRY), false) => "crates.io",
            (None, true) => "workspace",
            _ => return Err("unexpected package source".into()),
        };
        let reference = format!("{origin}:{}@{}", self.name, self.version);
        let executable = self.source.is_none()
            && self
                .targets
                .iter()
                .any(|target| target.kind.iter().any(|kind| kind == "bin"));
        let kind = if executable { "application" } else { "library" };
        let expression = declared_license(&self.license)?;
        let mut component = json!({
            "bom-ref": reference, "type": kind, "name": self.name, "version": self.version,
            "licenses": [{"expression": expression, "acknowledgement": "declared"}]
        });
        if self.source.is_some() {
            let digest = archives
                .get(&(self.name.as_str(), self.version.as_str()))
                .ok_or("missing crates.io checksum for resolved package")?;
            let url = format!(
                "https://static.crates.io/crates/{}/{}/download",
                self.name, self.version
            );
            let distribution = json!([{
                "type": "distribution", "url": url,
                "hashes": [{"alg": "SHA-256", "content": digest}]
            }]);
            component
                .as_object_mut()
                .ok_or("expected component object")?
                .insert("externalReferences".into(), distribution);
        }
        Ok((reference, component))
    }
}

fn valid_identifier(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'+'))
}

// Preserve reviewed declarations, including alternatives that cargo-deny evaluates separately.
fn declared_license(expression: &str) -> CheckResult<&str> {
    match expression {
        "MIT/Apache-2.0" => Ok("MIT OR Apache-2.0"),
        "Apache-2.0/MIT" => Ok("Apache-2.0 OR MIT"),
        "MIT"
        | "Apache-2.0"
        | "Unicode-3.0"
        | "GPL-3.0-or-later"
        | "MIT OR Apache-2.0"
        | "Apache-2.0 OR MIT"
        | "Unlicense OR MIT"
        | "Apache-2.0 OR GPL-2.0-only"
        | "(MIT OR Apache-2.0) AND Unicode-3.0" => Ok(expression),
        _ => Err("unreviewed SPDX expression in Cargo metadata".into()),
    }
}
