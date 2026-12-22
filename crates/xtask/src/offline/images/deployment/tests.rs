// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use serde_json::Value;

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
            let name = record.role.name();
            assert_eq!(image["type"], "container");
            assert_eq!(image["name"], format!("{name}.image.tar"));
            assert_eq!(image["properties"][0]["value"], platform);
            assert_eq!(image["hashes"][0]["content"], record.archive);
            let files = image["components"].as_array().unwrap();
            assert_eq!(files.len(), 2);
            assert_eq!(files[0]["hashes"][0]["content"], record.config);
            assert_eq!(files[1]["hashes"][0]["content"], record.layer);
            let binary = &files[1]["components"][0];
            assert_eq!(binary["name"], record.role.executable());
            assert_eq!(binary["hashes"][0]["content"], record.binary);
            let build = &binary["externalReferences"][0];
            assert_eq!(build["type"], "bom");
            assert_eq!(build["url"], format!("{name}-{arch}.cdx.json"));
            assert_eq!(build["hashes"][0]["content"], record.build);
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
