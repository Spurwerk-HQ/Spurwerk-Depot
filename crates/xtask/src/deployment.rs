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
}

impl Asset {
    fn name(self) -> String {
        let (role, architecture) = match self {
            Self::Base(arch) => ("base", arch),
            Self::Font => return "font".into(),
            Self::Library(arch) => ("library", arch),
            Self::Web(arch) => ("web", arch),
            Self::Worker(arch) => ("worker", arch),
        };
        let target = match architecture {
            Architecture::Amd64 => "amd64",
            Architecture::Arm64 => "arm64",
        };
        format!("{role}-linux-{target}")
    }

    fn kind(self) -> &'static str {
        match self {
            Self::Base(_) | Self::Web(_) | Self::Worker(_) => "container",
            Self::Library(_) => "library",
            Self::Font => "file",
        }
    }

    fn dependencies(self) -> Option<[Self; 3]> {
        match self {
            Self::Web(arch) | Self::Worker(arch) => {
                Some([Self::Base(arch), Self::Font, Self::Library(arch)])
            }
            Self::Base(_) | Self::Font | Self::Library(_) => None,
        }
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

/// Writes the synthetic deployment graph with its pinned fixture hashes.
///
/// # Errors
/// Returns an error on inconsistent inventory or output failure.
pub(super) fn write(writer: &mut impl Write) -> CheckResult {
    generate(PINS, writer)
}

fn generate(pins: &[(Asset, &str)], writer: &mut impl Write) -> CheckResult {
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
    for arch in [Architecture::Amd64, Architecture::Arm64] {
        if !assets.contains_key(&Asset::Web(arch)) || !assets.contains_key(&Asset::Worker(arch)) {
            return Err("missing platform image".into());
        }
    }
    let mut graph = BTreeMap::new();
    for (asset, (reference, _)) in &assets {
        let mut targets = BTreeSet::new();
        if let Some(dependencies) = asset.dependencies() {
            for dependency in dependencies {
                let (target, _) = assets
                    .get(&dependency)
                    .ok_or("missing deployment dependency")?;
                targets.insert(target.as_str());
            }
        }
        graph.insert(reference.as_str(), targets);
    }
    let components: Vec<&Value> = assets.values().map(|(_, component)| component).collect();
    sbom::write_inventory(writer, Lifecycle::SyntheticDeployment, &components, &graph)
}
