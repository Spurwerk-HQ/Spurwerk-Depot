// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Dependency boundaries for workspace packages.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use serde::Deserialize;

use super::CheckResult;

#[derive(Deserialize)]
pub(super) struct Graph {
    packages: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    rust_version: Option<String>,
    metadata: Metadata,
    dependencies: Vec<Dependency>,
}

#[derive(Deserialize)]
struct Dependency {
    name: String,
    path: Option<PathBuf>,
}

#[derive(Deserialize)]
struct Metadata {
    spwk: Component,
}

#[derive(Deserialize)]
struct Component {
    layer: u8,
    kind: Kind,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Kind {
    Kernel,
    Domain,
    Port,
    Engine,
    Adapter,
    Ui,
    App,
    Support,
    Backend,
    Connection,
    Storage,
    Platform,
    Importer,
    Exporter,
    Assistant,
    ClientProtocol,
}

impl Kind {
    fn is_implementation(&self) -> bool {
        match self {
            Self::Backend
            | Self::Connection
            | Self::Storage
            | Self::Platform
            | Self::Importer
            | Self::Exporter
            | Self::Assistant
            | Self::ClientProtocol => true,
            Self::Kernel
            | Self::Domain
            | Self::Port
            | Self::Engine
            | Self::Adapter
            | Self::Ui
            | Self::App
            | Self::Support => false,
        }
    }
}

impl Graph {
    pub(super) fn applications(&self) -> impl Iterator<Item = &str> {
        self.packages
            .iter()
            .filter(|p| matches!(p.metadata.spwk.kind, Kind::App))
            .map(|p| p.name.as_str())
    }

    pub(super) fn portable_packages(&self) -> impl Iterator<Item = &str> {
        self.packages
            .iter()
            .filter(|p| p.metadata.spwk.layer <= 2)
            .map(|p| p.name.as_str())
    }

    pub(super) fn check_rust_floor(&self) -> CheckResult {
        const EXPECTED: &str = env!("CARGO_PKG_RUST_VERSION");
        if self.packages.is_empty() || EXPECTED.is_empty() {
            return Err("missing workspace packages or Depot Rust minimum".into());
        }
        for package in &self.packages {
            let found = package.rust_version.as_deref().unwrap_or("undeclared");
            if found != EXPECTED {
                return Err(format!(
                    "{} requires Rust {found}, expected {EXPECTED}",
                    package.name
                )
                .into());
            }
        }
        Ok(())
    }

    pub(super) fn validate(&self) -> CheckResult {
        let index: BTreeMap<_, _> = self.packages.iter().map(|p| (p.name.as_str(), p)).collect();
        if index.is_empty() || index.len() != self.packages.len() {
            return Err("workspace package names must be present and unique".into());
        }
        let mut done = BTreeSet::new();
        let mut visiting = BTreeSet::new();
        for package in &self.packages {
            package.visit(&index, &mut visiting, &mut done)?;
        }
        Ok(())
    }
}

impl Package {
    fn visit<'a>(
        &'a self,
        index: &BTreeMap<&str, &'a Self>,
        visiting: &mut BTreeSet<&'a str>,
        done: &mut BTreeSet<&'a str>,
    ) -> CheckResult {
        if done.contains(self.name.as_str()) {
            return Ok(());
        }
        if !visiting.insert(&self.name) {
            return Err(format!("dependency cycle involving {}", self.name).into());
        }
        let source = &self.metadata.spwk;
        if source.layer > 4 {
            return Err(format!("unknown layer for {}", self.name).into());
        }
        for dependency in self.dependencies.iter().filter(|d| d.path.is_some()) {
            let name = dependency.name.as_str();
            let target = index
                .get(name)
                .ok_or_else(|| format!("{} depends on non-workspace path {name}", self.name))?;
            let component = &target.metadata.spwk;
            if component.layer > source.layer {
                return Err(format!("upward dependency from {} to {name}", self.name).into());
            }
            if component.kind.is_implementation()
                && !matches!(source.kind, Kind::App | Kind::Support)
            {
                return Err(format!("{} selects implementation {name}", self.name).into());
            }
            target.visit(index, visiting, done)?;
        }
        visiting.remove(self.name.as_str());
        done.insert(&self.name);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::Graph;

    #[test]
    fn domain_cannot_depend_on_a_web_package() {
        let input = r#"{"packages":[
            {"name":"domain","metadata":{"spwk":{"layer":1,"kind":"domain"}},
             "dependencies":[{"name":"web","path":"/web"}]},
            {"name":"web","metadata":{"spwk":{"layer":3,"kind":"ui"}},"dependencies":[]}
        ]}"#;
        let graph: Graph = serde_json::from_str(input).unwrap();
        assert!(graph.validate().is_err());
    }

    fn package(name: &str, layer: u8, kind: &str, edges: &[&str]) -> Value {
        let dependencies: Vec<_> = edges
            .iter()
            .map(|edge| serde_json::json!({"name": edge, "path": format!("/{edge}")}))
            .collect();
        serde_json::json!({
            "name": name, "metadata": {"spwk": {"layer": layer, "kind": kind}},
            "dependencies": dependencies
        })
    }

    fn graph(packages: &[Value]) -> serde_json::Result<Graph> {
        serde_json::from_value(serde_json::json!({"packages": packages}))
    }

    #[test]
    fn rejects_missing_or_unknown_metadata_and_external_paths() {
        assert!(graph(&[serde_json::json!({"name":"test", "dependencies":[]})]).is_err());
        assert!(graph(&[package("bad", 1, "other", &[])]).is_err());
        assert!(
            graph(&[package("bad", 5, "ui", &[])])
                .unwrap()
                .validate()
                .is_err()
        );
        assert!(
            graph(&[package("bad", 1, "domain", &["other"])])
                .unwrap()
                .validate()
                .is_err()
        );
    }

    #[test]
    fn checks_the_resolved_minimum_of_every_member() {
        assert!(graph(&[]).unwrap().check_rust_floor().is_err());
        let mut member = package("root", 4, "support", &[]);
        member["rust_version"] = env!("CARGO_PKG_RUST_VERSION").into();
        let mut workspace = graph(&[member, package("nested", 4, "support", &[])]).unwrap();
        assert!(workspace.check_rust_floor().is_err());
        for version in ["1.99", "2.0"] {
            workspace.packages[1].rust_version = Some(version.into());
            let error = workspace.check_rust_floor().unwrap_err().to_string();
            assert!(error.contains("nested"));
            assert!(error.contains(version));
        }
        workspace.packages[1].rust_version = Some(env!("CARGO_PKG_RUST_VERSION").into());
        workspace.check_rust_floor().unwrap();
    }

    #[test]
    fn rejects_cycles_within_a_layer() {
        let workspace = graph(&[
            package("one", 1, "domain", &["two"]),
            package("two", 1, "domain", &["one"]),
        ])
        .unwrap();
        assert!(workspace.validate().is_err());
    }

    #[test]
    fn separate_checks_select_each_application_and_skip_support_tools() {
        let workspace = graph(&[
            package("viewer", 4, "app", &["model"]),
            package("checks", 4, "support", &["model"]),
            package("model", 1, "domain", &[]),
            package("worker", 4, "app", &["model"]),
        ])
        .unwrap();
        workspace.validate().unwrap();
        assert!(workspace.applications().eq(["viewer", "worker"]));
    }

    #[test]
    fn only_composition_roots_can_select_implementations() {
        for kind in ["ui", "adapter", "storage", "connection", "app", "support"] {
            let workspace = graph(&[
                package("reader", 4, kind, &["database", "stock"]),
                package("database", 3, "storage", &["stock"]),
                package("stock", 1, "domain", &[]),
            ])
            .unwrap();
            assert_eq!(
                workspace.validate().is_ok(),
                matches!(kind, "app" | "support")
            );
            assert!(workspace.portable_packages().eq(["stock"]));
        }
    }
}
