// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Cargo build evidence for one isolated Linux application and target.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use serde::Deserialize;
use serde_json::{Value, json};

use super::CheckResult;

/// One supported I0 debug build.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Probe {
    package: &'static str,
    target: &'static str,
}

#[derive(Deserialize)]
struct Target {
    kind: Vec<String>,
    name: String,
}

#[derive(Deserialize)]
#[serde(tag = "reason", rename_all = "kebab-case")]
enum Message {
    CompilerArtifact {
        package_id: String,
        target: Target,
        executable: Option<PathBuf>,
    },
    BuildScriptExecuted {
        package_id: String,
    },
    BuildFinished {
        success: bool,
    },
}

/// Distinct package identities from one successful Cargo invocation.
pub(super) struct Build {
    probe: Probe,
    root: String,
    executable: PathBuf,
    packages: BTreeSet<String>,
}

impl Probe {
    /// Selects one application and architecture without accepting arbitrary Cargo flags.
    ///
    /// # Errors
    /// Rejects any other package or target.
    pub(crate) fn select(role: &str, architecture: &str) -> CheckResult<Self> {
        let package = match role {
            "gallery" => "spwk-depot-gallery",
            "preview-probe" => "spwk-depot-preview-probe",
            _ => return Err("unsupported probe role".into()),
        };
        let target = match architecture {
            "amd64" => "x86_64-unknown-linux-musl",
            "arm64" => "aarch64-unknown-linux-musl",
            _ => return Err("unsupported probe architecture".into()),
        };
        Ok(Self { package, target })
    }

    pub(super) fn build(self) -> CheckResult<Build> {
        let output = crate::cargo()
            .args([
                "build",
                "--locked",
                "--offline",
                "--message-format=json-render-diagnostics",
                "--package",
                self.package,
                "--bin",
                self.package,
                "--target",
                self.target,
            ])
            .stderr(Stdio::inherit())
            .output()?;
        if !output.status.success() {
            return Err("Cargo probe build failed".into());
        }
        self.collect(&output.stdout)
    }

    pub(super) fn collect(self, input: &[u8]) -> CheckResult<Build> {
        let mut packages = BTreeSet::new();
        let mut scripts = BTreeSet::new();
        let mut root = None;
        let mut finished = false;
        for message in serde_json::Deserializer::from_slice(input).into_iter::<Message>() {
            if finished {
                return Err("extra message after Cargo completion".into());
            }
            match message? {
                Message::CompilerArtifact {
                    package_id,
                    target,
                    executable,
                } => {
                    if let Some(path) = executable {
                        if root.is_some() || target.kind != ["bin"] || target.name != self.package {
                            return Err("unexpected probe executable".into());
                        }
                        root = Some((package_id.clone(), path));
                    }
                    packages.insert(package_id);
                }
                Message::BuildScriptExecuted { package_id } => {
                    scripts.insert(package_id);
                }
                Message::BuildFinished { success: true } => finished = true,
                Message::BuildFinished { success: false } => {
                    return Err("failed Cargo build".into());
                }
            }
        }
        if !finished || !scripts.is_subset(&packages) {
            return Err("incomplete probe build".into());
        }
        let (root, executable) = root.ok_or("missing probe binary")?;
        Ok(Build {
            probe: self,
            root,
            executable,
            packages,
        })
    }
}

impl Build {
    pub(super) fn write(
        &self,
        writer: &mut impl Write,
        target_directory: &Path,
        components: &BTreeMap<String, (&str, Value)>,
        graph: &BTreeMap<&str, BTreeSet<&str>>,
    ) -> CheckResult {
        let expected = target_directory
            .join(self.probe.target)
            .join("debug")
            .join(self.probe.package);
        if self.executable != expected {
            return Err("unexpected probe executable path".into());
        }
        let (root, (_, app)) = components
            .iter()
            .find(|(_, (id, _))| *id == self.root)
            .ok_or("unknown probe binary")?;
        if app["type"] != "application" || app["name"] != self.probe.package {
            return Err("probe identity mismatch".into());
        }
        let mut selected = BTreeMap::new();
        let mut pending = vec![root.as_str()];
        while let Some(reference) = pending.pop() {
            let (id, component) = components.get(reference).ok_or("unknown probe component")?;
            if self.packages.contains(*id) && selected.insert(reference, component).is_none() {
                let targets = graph.get(reference).ok_or("missing resolution node")?;
                pending.extend(targets.iter().copied());
            }
        }
        if selected.len() != self.packages.len() {
            return Err("unresolved or unreachable build package".into());
        }
        let entries: Vec<_> = selected.into_values().collect();
        let metadata = json!({
            "lifecycles": [{"phase":"build"}],
            "properties": [
                {"name":"depot:package", "value":self.probe.package},
                {"name":"depot:target", "value":self.probe.target}
            ]
        });
        serde_json::to_writer(writer, &super::document(metadata, &entries))?;
        Ok(())
    }
}
