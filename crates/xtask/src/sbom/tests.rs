// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Synthetic lock and metadata checks.

use serde_json::{Value, json};

const DIGEST: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const LOCAL: &str = "path+file:///synthetic/private/checkout#inventory@0.1.0";
const REGISTRY: &str = "registry+https://github.com/rust-lang/crates.io-index";

fn lock() -> String {
    format!(
        r#"version = 4

[[package]]
name = "inventory"
version = "0.1.0"
dependencies = [
 "article",
]

[[package]]
name = "article"
version = "1.0.0"
source = "{REGISTRY}"
checksum = "{DIGEST}"
"#
    )
}

fn metadata() -> Value {
    json!({
        "version": 1,
        "target_directory": "/private",
        "packages": [
            {
                "id": LOCAL, "name": "inventory", "version": "0.1.0",
                "license": "GPL-3.0-or-later", "source": null,
                "authors": ["private"], "targets": [{"kind":["bin"]}]
            },
            {
                "id": "lib", "name": "article", "version": "1.0.0",
                "license": "MIT/Apache-2.0", "source": REGISTRY,
                "targets": [{"kind":["lib"]}, {"kind":["bin"]}]
            }
        ],
        "workspace_members": [LOCAL],
        "resolve": {"nodes": [
            {"id": LOCAL, "deps": [{"pkg":"lib","name":"renamed"}]},
            {"id":"lib","deps":[]}
        ]}
    })
}

fn render(data: &Value, locked: &str) -> super::CheckResult<Value> {
    let mut output = Vec::new();
    super::generate(&serde_json::to_vec(data)?, locked, None, &mut output)?;
    Ok(serde_json::from_slice(&output)?)
}

#[test]
fn emits_the_resolved_graph_with_archive_integrity_and_declared_spdx_terms() {
    let bom = render(&metadata(), &lock()).unwrap();
    assert_eq!(bom["bomFormat"], "CycloneDX");
    assert_eq!(bom["specVersion"], "1.7");
    assert_eq!(bom["metadata"]["lifecycles"][0]["phase"], "pre-build");
    assert!(!bom.to_string().contains("private"));
    let library = &bom["components"][0];
    assert_eq!(library["name"], "article");
    assert_eq!(library["type"], "library");
    assert_eq!(library["licenses"][0]["expression"], "MIT OR Apache-2.0");
    assert_eq!(library["licenses"][0]["acknowledgement"], "declared");
    let archive = &library["externalReferences"][0];
    assert_eq!(archive["type"], "distribution");
    assert_eq!(
        archive["hashes"][0],
        json!({"alg": "SHA-256", "content": DIGEST})
    );
    let app = &bom["components"][1];
    assert_eq!(app["type"], "application");
    assert!(app.get("externalReferences").is_none());
    assert_eq!(bom["dependencies"][0]["dependsOn"], json!([]));
    assert_eq!(bom["dependencies"][1]["ref"], app["bom-ref"]);
    assert_eq!(
        bom["dependencies"][1]["dependsOn"],
        json!([library["bom-ref"]])
    );
}

#[test]
fn ordering_and_local_package_ids_do_not_affect_the_bill() {
    let mut data = metadata();
    data["packages"].as_array_mut().unwrap().reverse();
    data["resolve"]["nodes"].as_array_mut().unwrap().reverse();
    let moved = data.to_string().replace(LOCAL, "moved");
    let moved: Value = serde_json::from_str(&moved).unwrap();
    assert_eq!(
        render(&metadata(), &lock()).unwrap(),
        render(&moved, &lock()).unwrap()
    );
}

#[test]
fn rejects_broken_links_unknown_sources_and_path_leaks() {
    for (field, invalid) in [
        ("/resolve/nodes/0/deps/0/pkg", json!("missing")),
        ("/resolve/nodes/1/id", json!(LOCAL)),
        ("/resolve/nodes", json!([])),
        ("/packages/1/id", json!(LOCAL)),
        ("/packages/1/name", json!("file:///private")),
        ("/packages/1/license", json!("../../../private")),
        ("/packages/1/license", Value::Null),
        ("/packages/1/source", json!("git+file:///private")),
        ("/packages/1/source", Value::Null),
        ("/workspace_members", json!([])),
        ("/version", json!(2)),
    ] {
        let mut data = metadata();
        *data.pointer_mut(field).unwrap() = invalid;
        assert!(render(&data, &lock()).is_err(), "{field}");
    }
}

#[test]
fn rejects_missing_ambiguous_malformed_or_mismatched_lock_evidence() {
    for bad in [
        lock().replace("version = 4", "version = 3"),
        lock().replace(DIGEST, "abc"),
        lock().replace(DIGEST, &"z".repeat(DIGEST.len())),
        lock().replace("1.0.0", "1.1.0"),
        lock().replace(REGISTRY, "git+file:///private"),
        lock().replace("checksum", "other"),
        lock().replace("checksum", &format!("checksum = \"{DIGEST}\"\nchecksum")),
        format!("{}\n{}", lock(), lock()),
    ] {
        assert!(render(&metadata(), &bad).is_err());
    }
}

fn probe_bill(messages: &[Value]) -> super::CheckResult<Value> {
    let probe = super::probe::Probe::select("preview-probe", "amd64")?;
    let mut input = Vec::new();
    for message in messages {
        serde_json::to_writer(&mut input, message)?;
        input.push(b'\n');
    }
    let build = probe.collect(&input)?;
    let mut data = metadata();
    data["packages"][0]["name"] = json!("spwk-depot-preview-probe");
    let mut output = Vec::new();
    super::generate(
        &serde_json::to_vec(&data)?,
        &lock(),
        Some(&build),
        &mut output,
    )?;
    Ok(serde_json::from_slice(&output)?)
}

fn binary() -> Value {
    json!({
        "reason":"compiler-artifact", "package_id":LOCAL,
        "executable":"/private/x86_64-unknown-linux-musl/debug/spwk-depot-preview-probe",
        "target":{"name":"spwk-depot-preview-probe","kind":["bin"]}
    })
}

fn finished() -> Value {
    json!({"reason":"build-finished","success":true})
}

#[test]
fn build_observations_exclude_dormant_packages_and_private_paths() {
    let bill = probe_bill(&[binary(), finished()]).expect("single executable");
    assert_eq!(bill["components"].as_array().expect("list").len(), 1);
    assert_eq!(bill["components"][0]["name"], "spwk-depot-preview-probe");
    assert_eq!(bill["metadata"]["lifecycles"][0]["phase"], "build");
    assert!(bill.to_string().contains("x86_64-unknown-linux-musl"));
    assert!(!bill.to_string().contains("private"));
    assert!(bill.get("dependencies").is_none());
}

#[test]
fn probe_must_come_from_the_reported_target_directory() {
    let mut other = binary();
    other["executable"] = json!("/other/x86_64-unknown-linux-musl/debug/spwk-depot-preview-probe");
    assert!(probe_bill(&[other, finished()]).is_err());
}

#[test]
fn shared_build_steps_count_once_and_keep_the_archive_digest() {
    let library = json!({
        "reason":"compiler-artifact","package_id":"lib","executable":null,
        "target":{"name":"article","kind":["lib"]},"fresh":true
    });
    let script = json!({"reason":"build-script-executed","package_id":"lib"});
    let bill = probe_bill(&[library.clone(), script, library, binary(), finished()])
        .expect("cached package and binary");
    assert_eq!(bill["components"].as_array().expect("list").len(), 2);
    assert_eq!(
        bill["components"][0]["externalReferences"][0]["hashes"][0]["content"],
        DIGEST
    );
}

#[test]
fn missing_or_inconsistent_build_evidence_fails_closed() {
    let end = finished();
    for messages in [
        vec![end.clone()],
        vec![binary()],
        vec![binary(), end.clone(), end.clone()],
        vec![binary(), binary(), end.clone()],
        vec![binary(), json!({"reason":"build-finished","success":false})],
        vec![json!({"reason":"unrecognised"}), binary(), end.clone()],
        vec![
            json!({"reason":"build-script-executed","package_id":"lib"}),
            binary(),
            end,
        ],
    ] {
        assert!(probe_bill(&messages).is_err());
    }
    for (field, value) in [
        ("package_id", json!("foreign")),
        ("package_id", json!("lib")),
        ("target", json!({"name":"other","kind":["bin"]})),
        (
            "executable",
            json!("/aarch64-unknown-linux-musl/debug/spwk-depot-preview-probe"),
        ),
    ] {
        let mut wrong = binary();
        wrong[field] = value;
        assert!(probe_bill(&[wrong, finished()]).is_err());
    }
}

#[test]
fn unrelated_known_package_cannot_join_a_probe_inventory() {
    let probe = super::probe::Probe::select("preview-probe", "amd64").expect("role");
    let extra = json!({
        "reason":"compiler-artifact","package_id":"lib","executable":null,
        "target":{"name":"article","kind":["lib"]}
    });
    let reports = format!("{extra}\n{}\n{}", binary(), finished());
    let build = probe.collect(reports.as_bytes()).expect("valid messages");
    let mut data = metadata();
    data["packages"][0]["name"] = json!("spwk-depot-preview-probe");
    data["resolve"]["nodes"][0]["deps"] = json!([]);
    let mut output = Vec::new();
    let result = super::generate(
        &serde_json::to_vec(&data).expect("metadata"),
        &lock(),
        Some(&build),
        &mut output,
    );
    assert!(result.is_err());
    assert_eq!(output, b"");
}

#[test]
fn only_the_two_approved_applications_and_platforms_are_selectable() {
    for role in ["gallery", "preview-probe"] {
        for architecture in ["amd64", "arm64"] {
            assert!(super::probe::Probe::select(role, architecture).is_ok());
        }
    }
    for (role, architecture) in [
        ("xtask", "amd64"),
        ("gallery", "native"),
        ("--release", "arm64"),
    ] {
        assert!(super::probe::Probe::select(role, architecture).is_err());
    }
}
