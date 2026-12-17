// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Synthetic deployment inventory checks.

use serde_json::{Value, json};

fn render() -> Vec<u8> {
    let mut bytes = Vec::new();
    super::write(&mut bytes).expect("write the deployment fixture");
    bytes
}

#[test]
fn emits_a_stable_inventory_for_both_roles_and_platforms() {
    let bytes = render();
    assert_eq!(bytes, render());
    assert_eq!(
        bytes,
        include_bytes!("../../../signature-check/fixtures/deployment.cdx.json").as_slice()
    );
    let bill: Value = serde_json::from_slice(&bytes).expect("CycloneDX JSON");
    assert_eq!(bill["bomFormat"], "CycloneDX");
    assert_eq!(bill["specVersion"], "1.7");
    assert_eq!(
        bill["metadata"]["lifecycles"][0]["name"],
        "synthetic-deployment"
    );
    let components = bill["components"].as_array().expect("component inventory");
    let nodes = bill["dependencies"].as_array().expect("dependency graph");
    assert_eq!(components.len(), 9);
    assert_eq!(nodes.len(), 9);
    for architecture in ["amd64", "arm64"] {
        for role in ["web", "worker"] {
            let image = format!("synthetic:{role}-linux-{architecture}");
            let node = nodes
                .iter()
                .find(|node| node["ref"] == image)
                .expect("platform image");
            assert_eq!(
                node["dependsOn"],
                json!([
                    format!("synthetic:base-linux-{architecture}"),
                    "synthetic:font",
                    format!("synthetic:library-linux-{architecture}")
                ]),
                "{image}"
            );
        }
    }
}

#[test]
fn rejects_every_missing_or_duplicate_component_before_writing() {
    for index in 0..super::PINS.len() {
        let mut pins = super::PINS.to_vec();
        let entry = pins.remove(index);
        let mut output = Vec::new();
        assert!(
            super::generate(&pins, &mut output).is_err(),
            "missing {entry:?}"
        );
        pins.extend([entry, entry]);
        assert!(
            super::generate(&pins, &mut output).is_err(),
            "duplicate {entry:?}"
        );
        assert!(output.is_empty(), "partial inventory for {entry:?}");
    }
}

#[test]
fn input_order_does_not_change_the_document() {
    let mut reversed = super::PINS.to_vec();
    reversed.reverse();
    let mut output = Vec::new();
    super::generate(&reversed, &mut output).expect("permuted fixture");
    assert_eq!(output, render());
}

#[test]
fn binds_each_pin_and_lists_the_five_shared_components_as_leaves() {
    let bill: Value = serde_json::from_slice(&render()).expect("CycloneDX JSON");
    let components = bill["components"].as_array().expect("component inventory");
    let nodes = bill["dependencies"].as_array().expect("dependency graph");
    for &(asset, digest) in super::PINS {
        let name = asset.name();
        let entry = components
            .iter()
            .find(|entry| entry["name"] == name)
            .expect("component");
        let reference = format!("synthetic:{name}");
        assert_eq!(entry["bom-ref"], reference);
        assert_eq!(entry["version"], "synthetic-v1", "{name}");
        assert_eq!(
            entry["hashes"],
            json!([{"alg": "SHA-256", "content": digest}]),
            "{name}"
        );
        let kind = match name.as_str() {
            "font" => "file",
            "library-linux-amd64" | "library-linux-arm64" => "library",
            _ => "container",
        };
        assert_eq!(entry["type"], kind, "{name}");
        if !name.starts_with("web-") && !name.starts_with("worker-") {
            let node = nodes
                .iter()
                .find(|node| node["ref"] == reference)
                .expect("leaf node");
            assert_eq!(node["dependsOn"], json!([]), "{name}");
        }
    }
}
