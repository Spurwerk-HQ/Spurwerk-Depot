// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Synthetic deployment inventory for both Depot roles on both Linux architectures.

#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;

use serde_json::{Value, json};

use super::CheckResult;
use super::sbom::{self, Lifecycle};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Architecture {
    Amd64,
    Arm64,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Asset {
    Base(Architecture),
    Font,
    Library(Architecture),
    Web(Architecture),
    Worker(Architecture),
    Postgres(Architecture),
    Bundled(Architecture),
    Provided(Architecture),
}

impl Asset {
    #[must_use]
    fn name(self) -> String {
        let (role, architecture) = match self {
            Self::Base(arch) => ("base", arch),
            Self::Font => return "font".into(),
            Self::Library(arch) => ("library", arch),
            Self::Web(arch) => ("web", arch),
            Self::Worker(arch) => ("worker", arch),
            Self::Postgres(arch) => ("postgres", arch),
            Self::Bundled(arch) => ("bundled", arch),
            Self::Provided(arch) => ("provided", arch),
        };
        let target = match architecture {
            Architecture::Amd64 => "amd64",
            Architecture::Arm64 => "arm64",
        };
        format!("{role}-linux-{target}")
    }

    #[must_use]
    fn kind(self) -> &'static str {
        match self {
            Self::Base(_) | Self::Web(_) | Self::Worker(_) | Self::Postgres(_) => "container",
            Self::Library(_) => "library",
            Self::Font | Self::Bundled(_) | Self::Provided(_) => "file",
        }
    }

    fn dependencies(self) -> impl Iterator<Item = Self> {
        let edges = match self {
            Self::Web(arch) | Self::Worker(arch) => [
                Some(Self::Base(arch)),
                Some(Self::Font),
                Some(Self::Library(arch)),
            ],
            Self::Bundled(arch) => [
                Some(Self::Web(arch)),
                Some(Self::Worker(arch)),
                Some(Self::Postgres(arch)),
            ],
            Self::Provided(arch) => [Some(Self::Web(arch)), Some(Self::Worker(arch)), None],
            Self::Base(_) | Self::Font | Self::Library(_) | Self::Postgres(_) => [None; 3],
        };
        edges.into_iter().flatten()
    }
}

// SHA-256 over ASCII "fixture <role> <arch>" or "fixture font", without a terminator.
const PINS: &[(Asset, &str)] = {
    use Architecture::{Amd64, Arm64};
    use Asset::{Base, Font, Library, Web, Worker};

    &[
        (
            Base(Amd64),
            "06bbade1ab7ab9bba323258dd0afa2b6e4b92bf1bdc1aac328cbba71071e9842",
        ),
        (
            Base(Arm64),
            "f7508a0c94724b0bea51feca11ab03042eefe90e2e353ca4edd125bee3390edb",
        ),
        (
            Font,
            "64b400616bfdd56c7d6877789730f3ab3b83f9295ac9b18dc2f8c93b43b29d8c",
        ),
        (
            Library(Amd64),
            "03cb19b584659e9716d30e1543e15e046bde4a8706132e36a05d6ea44feaf3c0",
        ),
        (
            Library(Arm64),
            "c85c1e2658b9e42082fb8c4a1faf56dc8b46feced98bc0c15ba6700df51952a9",
        ),
        (
            Web(Amd64),
            "804321a69b7149724f65fcb27bd4222d96951131d6328960d39b4c8275f91fe5",
        ),
        (
            Web(Arm64),
            "12eda541729004ce191d9d1716cb107cda105962eba9265e36ea7f1eeafc7e6f",
        ),
        (
            Worker(Amd64),
            "4bee55b1d7d2f6d9df1daccb61299b8ca53f70cd4b7b2b8be3d00977290f55ae",
        ),
        (
            Worker(Arm64),
            "9b404473eafae8fb4a8ebe03b46193b5899b6863ea5a69ce7c109b883da2ba8f",
        ),
    ]
};

const ARCHIVE_PINS: &[(Asset, &str)] = {
    use Architecture::{Amd64, Arm64};
    use Asset::{Bundled, Postgres, Provided};

    &[
        (
            Bundled(Amd64),
            "a58f8e62a77b1d292de9037ac759548206c947919e51ba17d243fc15f58d7841",
        ),
        (
            Bundled(Arm64),
            "7faa6f47e29329af5fb3079e5a6601a0b509b763d414d9e92baa12cef4f3f5ac",
        ),
        (
            Provided(Amd64),
            "453ac67a83b68626c28c980b6fbd8a73950d254e207b01bc36f50470d3421094",
        ),
        (
            Provided(Arm64),
            "e266cdb7bee1821234170a746d58be5e2c8c755b9957058b221d2e312d4cf8cd",
        ),
        (
            Postgres(Amd64),
            "9e1f31c1ff817866d13bdb69e8f077b069fdb8da4acc7dca9d5ecc864d239aa8",
        ),
        (
            Postgres(Arm64),
            "9993f3dc524d5e10c8c903ad7ed1bdfc0e734a97dbf16cc6df57da5a011e79d5",
        ),
    ]
};

/// Writes one synthetic package and its transitive dependencies.
///
/// # Errors
/// Returns an error for an unknown package, incomplete graph or output failure.
pub(super) fn write_package(name: &str, writer: &mut impl Write) -> CheckResult {
    let pins = PINS.iter().chain(ARCHIVE_PINS);
    let root = pins
        .clone()
        .map(|&(asset, _)| asset)
        .find(|asset| {
            matches!(
                asset,
                Asset::Web(_) | Asset::Worker(_) | Asset::Bundled(_) | Asset::Provided(_)
            ) && asset.name() == name
        })
        .ok_or("unknown synthetic package")?;
    let mut selected = BTreeSet::new();
    let mut pending = vec![root];
    while let Some(asset) = pending.pop() {
        if selected.insert(asset) {
            pending.extend(asset.dependencies());
        }
    }
    write_graph(pins.filter(|(asset, _)| selected.contains(asset)), writer)
}

/// Writes the synthetic deployment graph with its pinned fixture hashes.
///
/// # Errors
/// Returns an error on inconsistent inventory or output failure.
pub(super) fn write(writer: &mut impl Write) -> CheckResult {
    generate(PINS, writer)
}

fn generate(pins: &[(Asset, &str)], writer: &mut impl Write) -> CheckResult {
    for arch in [Architecture::Amd64, Architecture::Arm64] {
        for image in [Asset::Web(arch), Asset::Worker(arch)] {
            if !pins.iter().any(|&(asset, _)| asset == image) {
                return Err("missing platform image".into());
            }
        }
    }
    write_graph(pins, writer)
}

fn write_graph<'a>(
    pins: impl IntoIterator<Item = &'a (Asset, &'a str)>,
    writer: &mut impl Write,
) -> CheckResult {
    let mut assets = BTreeMap::new();
    for &(asset, digest) in pins {
        let name = asset.name();
        let reference = format!("synthetic:{name}");
        let component = json!({
            "bom-ref": reference, "type": asset.kind(), "name": name, "version": "synthetic-v1",
            "hashes": [{"alg": "SHA-256", "content": digest}]
        });
        if assets.insert(asset, (reference, component)).is_some() {
            return Err("duplicate deployment component".into());
        }
    }
    let mut graph = BTreeMap::new();
    for (asset, (reference, _)) in &assets {
        let mut targets = BTreeSet::new();
        for dependency in asset.dependencies() {
            let (target, _) = assets
                .get(&dependency)
                .ok_or("missing deployment dependency")?;
            targets.insert(target.as_str());
        }
        graph.insert(reference.as_str(), targets);
    }
    let components: Vec<&Value> = assets.values().map(|(_, component)| component).collect();
    sbom::write_inventory(writer, Lifecycle::SyntheticDeployment, &components, &graph)
}
