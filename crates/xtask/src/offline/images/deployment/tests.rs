// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use serde_json::{Value, json};

use super::{Materials, Role, generate, require_match};

fn sample(
    role: Role,
    [archive, config, layer, binary]: &[String; 4],
    build: String,
) -> Materials<'_> {
    Materials {
        role,
        archive,
        config,
        layer,
        binary,
        build,
    }
}

fn digests() -> [[String; 4]; 2] {
    std::array::from_fn(|i| std::array::from_fn(|j| format!("{i:032x}{j:032x}")))
}

fn assert_digest(component: &Value, digest: &str) {
    assert_eq!(
        component["hashes"],
        json!([{"alg": "SHA-256", "content": digest}])
    );
}

fn assert_blob(component: &Value, digest: &str) {
    assert_eq!(component["type"], "file");
    assert_eq!(component["name"], format!("blobs/sha256/{digest}"));
    assert_digest(component, digest);
}

#[test]
fn native_inventories_bind_each_build_to_its_own_image() {
    for arch in ["amd64", "arm64"] {
        let platform = format!("linux/{arch}");
        let [gallery, worker] = digests();
        let records = [
            sample(Role::Gallery, &gallery, "a".repeat(64)),
            sample(Role::Preview, &worker, "b".repeat(64)),
        ];
        let bytes = generate(&records, &platform).unwrap();
        assert_eq!(bytes, generate(&records, &platform).unwrap());
        let bill: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(bill["specVersion"], "1.7");
        assert_eq!(
            bill["metadata"]["lifecycles"][0]["name"],
            "i0-native-deployment"
        );
        let images = bill["components"].as_array().unwrap();
        assert_eq!(images.len(), 2);
        for (image, record) in images.iter().zip(&records) {
            let (name, executable) = match record.role {
                Role::Gallery => ("gallery", "spwk-depot-gallery"),
                Role::Preview => ("preview-probe", "spwk-depot-preview-probe"),
            };
            assert_eq!(image["type"], "container");
            assert_eq!(image["name"], format!("{name}.image.tar"));
            assert_eq!(
                image["properties"],
                json!([{"name": "spurwerk:platform", "value": platform}])
            );
            assert_digest(image, record.archive);
            let files = image["components"].as_array().unwrap();
            assert_eq!(files.len(), 2);
            assert_blob(&files[0], record.config);
            assert_blob(&files[1], record.layer);
            assert!(files[0].get("components").is_none());
            let applications = files[1]["components"].as_array().unwrap();
            assert_eq!(applications.len(), 1);
            let binary = &applications[0];
            assert_eq!(binary["type"], "application");
            assert_eq!(binary["name"], executable);
            assert_digest(binary, record.binary);
            let references = binary["externalReferences"].as_array().unwrap();
            assert_eq!(references.len(), 1);
            let build = &references[0];
            assert_eq!(build["type"], "bom");
            assert_eq!(build["url"], format!("{name}-{arch}.cdx.json"));
            assert_digest(build, &record.build);
        }
    }
}

#[test]
fn substituted_material_or_misplaced_role_cannot_pass_recheck() {
    let host = "linux/amd64";
    let [first_set, second_set] = digests();
    let gallery = sample(Role::Gallery, &first_set, "a".repeat(64));
    let worker = sample(Role::Preview, &second_set, "b".repeat(64));
    let mut records = [gallery, worker];
    let expected = generate(&records, host).unwrap();
    require_match(&expected, &expected[..]).unwrap();
    assert!(require_match(&expected, std::io::empty()).is_err());
    assert!(require_match(&expected, &expected[1..]).is_err());
    let [first, second] = &mut records;
    std::mem::swap(&mut first.binary, &mut second.binary);
    let swapped = generate(&records, host).unwrap();
    assert_eq!(expected.len(), swapped.len());
    assert!(require_match(&swapped, &expected[..]).is_err());
    assert!(generate(&records, "linux/unknown").is_err());
    records.swap(0, 1);
    assert!(generate(&records, host).is_err());
    records[0] = sample(Role::Gallery, &second_set, "b".repeat(64));
    assert!(generate(&records, host).is_err());
}

#[test]
fn swap_control_changes_only_the_executable_digests_on_both_hosts() {
    for host in ["linux/amd64", "linux/arm64"] {
        let [gallery, worker] = digests();
        let inputs = [
            sample(Role::Gallery, &gallery, "a".repeat(64)),
            sample(Role::Preview, &worker, "b".repeat(64)),
        ];
        let original = generate(&inputs, host).unwrap();
        let mut expected: Value = serde_json::from_slice(&original).unwrap();
        for (index, digest) in [worker[3].as_str(), gallery[3].as_str()].iter().enumerate() {
            let layer = &mut expected["components"][index]["components"][1];
            layer["components"][0]["hashes"][0]["content"] = json!(digest);
        }
        let changed = super::swapped_document(inputs, host).unwrap();
        assert_eq!(changed.len(), original.len());
        assert_ne!(changed, original);
        assert_eq!(serde_json::from_slice::<Value>(&changed).unwrap(), expected);
    }
}

#[test]
fn identical_executables_cannot_exercise_the_swap_control() {
    let [gallery, mut worker] = digests();
    worker[3].clone_from(&gallery[3]);
    let inputs = [
        sample(Role::Gallery, &gallery, "a".repeat(64)),
        sample(Role::Preview, &worker, "b".repeat(64)),
    ];
    assert!(super::swapped_document(inputs, "linux/amd64").is_err());
}

#[test]
fn replacing_any_digest_changes_the_deployment_bytes() {
    let [gallery, worker] = digests();
    let records = [
        sample(Role::Gallery, &gallery, "a".repeat(64)),
        sample(Role::Preview, &worker, "b".repeat(64)),
    ];
    let bytes = generate(&records, "linux/arm64").unwrap();
    let text = str::from_utf8(&bytes).unwrap();
    for digest in gallery
        .iter()
        .chain(&worker)
        .chain(records.iter().map(|record| &record.build))
    {
        let changed = text.replace(digest, &"f".repeat(64));
        assert_eq!(changed.len(), bytes.len());
        assert!(require_match(&bytes, changed.as_bytes()).is_err());
    }
}
