// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::fs;

use serde_json::{Value, json};

use super::{Materials, Role, generate, require_match};
use crate::CheckResult;
use crate::offline::staging;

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
        embedded: &[],
        build,
    }
}

fn digests() -> [[String; 4]; 2] {
    std::array::from_fn(|i| std::array::from_fn(|j| format!("{i:032x}{j:032x}")))
}

#[test]
fn existing_inventory_survives_and_new_inventory_is_removed_after_use() -> CheckResult {
    let source = staging::scratch("existing-inventory")?;
    let path = source.join(super::NAME);
    let document = b"synthetic inventory";
    fs::write(&path, b"keep")?;
    let occupied = super::with_checked_file(&source, document, || {
        panic!("an occupied path must prevent signing")
    });
    assert!(occupied.is_err());
    assert_eq!(fs::read(&path)?, b"keep");
    fs::remove_file(&path)?;

    super::with_checked_file(&source, document, || {
        assert_eq!(fs::read(&path)?, document);
        Ok(())
    })?;
    assert!(!path.try_exists()?);
    fs::remove_dir(source)?;
    Ok(())
}

#[test]
fn changed_inventory_stops_the_next_load_and_is_removed() -> CheckResult {
    let source = staging::scratch("changed-inventory")?;
    let path = source.join(super::NAME);
    let [gallery, worker] = digests();
    let mut inputs = [
        sample(Role::Gallery, &gallery, "a".repeat(64)),
        sample(Role::Preview, &worker, "b".repeat(64)),
    ];
    let host = "linux/arm64";
    let document = generate(&inputs, host)?;
    let substitutions = super::swapped_documents(&mut inputs, host, &document)?;
    for changed in substitutions {
        let refusal = super::with_checked_file(&source, &document, || {
            super::check_file(&source, &document).expect("genuine inventory");
            fs::write(&path, changed)?;
            super::check_file(&source, &document)
        });
        assert_eq!(
            refusal
                .expect_err("changed file must block loading")
                .to_string(),
            "offline archive inventory changed"
        );
        assert!(!path.try_exists()?);
    }
    fs::remove_dir(source)?;
    Ok(())
}

#[test]
fn installation_and_inventory_cleanup_failures_are_both_visible() -> CheckResult {
    let source = staging::scratch("blocked-inventory")?;
    let path = source.join(super::NAME);
    let result = super::with_checked_file(&source, b"synthetic inventory", || {
        fs::remove_file(&path)?;
        fs::create_dir(&path)?;
        Err("installation refused".into())
    });
    fs::remove_dir(path)?;
    fs::remove_dir(source)?;
    let message = result
        .expect_err("both failures must propagate")
        .to_string();
    assert!(message.contains("installation refused"), "{message}");
    assert!(message.contains("Cleanup failed"), "{message}");
    Ok(())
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
        let mut records = [
            sample(Role::Gallery, &gallery, "a".repeat(64)),
            sample(Role::Preview, &worker, "b".repeat(64)),
        ];
        let files = super::super::embedded::tests::sample();
        records[0].embedded = &files;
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
            if record.role == Role::Gallery {
                assert_eq!(binary["components"], json!(record.embedded));
            } else {
                assert!(binary.get("components").is_none());
            }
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
fn altered_asset_inventory_stops_the_next_load() {
    let [gallery, worker] = digests();
    let files = super::super::embedded::tests::sample();
    let mut changed = files.clone();
    changed.last_mut().unwrap()["components"][0]["hashes"][0]["content"] = json!("d".repeat(64));
    let mut records = [
        sample(Role::Gallery, &gallery, "a".repeat(64)),
        sample(Role::Preview, &worker, "b".repeat(64)),
    ];
    records[0].embedded = &files;
    let host = "linux/amd64";
    let original = generate(&records, host).unwrap();
    for replacement in [&changed[..], &files[1..], &[]] {
        records[0].embedded = replacement;
        let altered = generate(&records, host).unwrap();
        assert!(require_match(&original, &altered[..]).is_err());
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
fn each_control_swaps_one_pair_of_digests_and_its_blob_paths() {
    for host in ["linux/amd64", "linux/arm64"] {
        let [gallery, worker] = digests();
        let mut inputs = [
            sample(Role::Gallery, &gallery, "a".repeat(64)),
            sample(Role::Preview, &worker, "b".repeat(64)),
        ];
        let original = generate(&inputs, host).expect("native inventory");
        let text = str::from_utf8(&original).expect("inventory JSON");
        let controls =
            super::swapped_documents(&mut inputs, host, &original).expect("substitution controls");
        assert_eq!(
            generate(&inputs, host).expect("restored inventory"),
            original
        );
        let pairs = gallery
            .iter()
            .zip(&worker)
            .chain([(&inputs[0].build, &inputs[1].build)]);
        assert_eq!(controls.len(), 5);
        for (changed, (first, second)) in controls.iter().zip(pairs) {
            let expected = text
                .replace(first, "<swapped>")
                .replace(second, first)
                .replace("<swapped>", second);
            assert_eq!(str::from_utf8(changed).expect("control JSON"), expected);
            assert!(require_match(&original, &changed[..]).is_err());
        }
    }
}

#[test]
fn an_identical_pair_cannot_exercise_all_controls() {
    let [gallery, worker] = digests();
    for index in 0..=gallery.len() {
        let mut other = worker.clone();
        let build = if index == gallery.len() {
            "a".repeat(64)
        } else {
            other[index].clone_from(&gallery[index]);
            "b".repeat(64)
        };
        let mut inputs = [
            sample(Role::Gallery, &gallery, "a".repeat(64)),
            sample(Role::Preview, &other, build),
        ];
        let original = generate(&inputs, "linux/amd64").expect("inventory");
        assert!(super::swapped_documents(&mut inputs, "linux/amd64", &original).is_err());
    }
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
