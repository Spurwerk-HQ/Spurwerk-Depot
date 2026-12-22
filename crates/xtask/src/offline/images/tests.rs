// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Image metadata, confinement and output checks for the native archive trial.

use serde_json::json;

use super::identity::Identity;
use super::{Engine, Role, run};

const CONFIG: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const LAYER: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdee";
const TAG: &str = "localhost/depot-i0:trial";

fn sample() -> Identity {
    Identity {
        tag: TAG.to_owned(),
        role: Role::Gallery,
        layer: format!("sha256:{LAYER}"),
    }
}

#[test]
fn accepts_only_a_single_saved_image_and_a_local_config_member() {
    let identity = sample();
    let entry = json!({
        "RepoTags": [TAG],
        "Config": format!("blobs/sha256/{CONFIG}"),
        "Layers": [format!("blobs/sha256/{LAYER}")]
    });
    let encoded = |item: &serde_json::Value| json!([item]).to_string();
    assert_eq!(
        identity.members(&encoded(&entry)).unwrap().config,
        members().config
    );
    for path in [
        &format!("{CONFIG}.json"),
        "../config.json",
        "/config.json",
        "blobs/sha256/short",
        "--to-command",
    ] {
        let mut bad = entry.clone();
        bad["Config"] = json!(path);
        assert!(identity.members(&encoded(&bad)).is_err(), "{path}");
    }
    for (field, invalid) in [
        ("RepoTags", json!(["different"])),
        ("RepoTags", json!([TAG, TAG])),
        ("Layers", json!([])),
        ("Layers", json!(["one", "two"])),
    ] {
        let mut bad = entry.clone();
        bad[field] = invalid;
        assert!(identity.members(&encoded(&bad)).is_err(), "{field}");
    }
    for invalid in [json!([]), json!([entry, entry])] {
        assert!(identity.members(&invalid.to_string()).is_err());
    }
}

#[test]
fn refuses_saved_layers_that_do_not_name_the_imported_filesystem() {
    let identity = sample();
    let mut entry = json!([{
        "RepoTags": [TAG],
        "Config": format!("blobs/sha256/{CONFIG}"),
        "Layers": [format!("blobs/sha256/{LAYER}")]
    }]);
    identity.members(&entry.to_string()).unwrap();
    for member in [
        format!("blobs/sha256/{CONFIG}"),
        format!("blobs/sha512/{LAYER}"),
        format!("../blobs/sha256/{LAYER}"),
        format!("blobs/sha256/{LAYER}/extra"),
        format!("blobs/sha256/{}", LAYER.to_uppercase()),
        "blobs/sha256/short".to_owned(),
        "layer.tar".to_owned(),
    ] {
        entry[0]["Layers"][0] = json!(member);
        assert!(identity.members(&entry.to_string()).is_err(), "{member}");
    }
}

#[test]
fn rejects_one_blob_claimed_as_both_configuration_and_filesystem() {
    let identity = sample();
    let member = format!("blobs/sha256/{LAYER}");
    let document = json!([{
        "RepoTags": [TAG],
        "Config": member,
        "Layers": [member]
    }]);
    assert!(identity.members(&document.to_string()).is_err());
}

const MANIFEST: &str =
    "blobs/sha256/0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcded";
const LEGACY: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdec";

fn members() -> super::identity::Members {
    super::identity::Members {
        config: format!("blobs/sha256/{CONFIG}"),
        layer: format!("blobs/sha256/{LAYER}"),
    }
}

#[test]
fn three_docker_members_alone_cannot_prove_the_saved_image() {
    let members = members();
    let partial = format!("{}\nmanifest.json\n{}\n", members.layer, members.config);
    assert!(super::layout::legacy_digest(&members, MANIFEST, &partial).is_err());
}

#[test]
fn requires_each_exported_member_once_and_only_one_legacy_blob() {
    use super::layout::legacy_digest;

    let members = members();
    let legacy = format!("blobs/sha256/{LEGACY}");
    let expected = format!(
        "blobs/\nblobs/sha256/\n{}\n{legacy}\n{MANIFEST}\n{}\n\
         index.json\nmanifest.json\noci-layout\nrepositories\n",
        members.layer, members.config,
    );
    assert_eq!(
        legacy_digest(&members, MANIFEST, &expected).unwrap(),
        LEGACY
    );
    for name in expected.lines() {
        let line = format!("{name}\n");
        assert!(legacy_digest(&members, MANIFEST, &expected.replace(&line, "")).is_err());
        assert!(legacy_digest(&members, MANIFEST, &format!("{expected}{line}")).is_err());
        assert!(legacy_digest(&members, MANIFEST, &expected.replace(name, "other")).is_err());
    }
    for path in ["../other", "blobs/sha256/short", &members.layer, MANIFEST] {
        assert!(legacy_digest(&members, MANIFEST, &expected.replace(&legacy, path)).is_err());
    }
    assert!(legacy_digest(&members, &members.layer, &expected).is_err());
    assert!(legacy_digest(&members, MANIFEST, &format!("{expected}extra\n")).is_err());
}

#[test]
fn both_views_reference_the_same_tag_sizes_and_content() {
    use super::layout::{Sizes, expected_manifest, expected_references};

    let bytes = expected_manifest(
        &members(),
        Sizes {
            config: 31,
            layer: 1024,
        },
    )
    .unwrap();
    let manifest: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(manifest["config"]["digest"], format!("sha256:{CONFIG}"));
    assert_eq!(manifest["config"]["size"], 31);
    assert_eq!(manifest["layers"][0]["digest"], format!("sha256:{LAYER}"));
    assert_eq!(manifest["layers"][0]["size"], 1024);
    let digest = MANIFEST.strip_prefix("blobs/sha256/").unwrap();
    let (index, repos) = expected_references(&sample(), digest, bytes.len()).unwrap();
    let index: serde_json::Value = serde_json::from_slice(&index).unwrap();
    let reference = &index["manifests"][0];
    assert_eq!(reference["size"], bytes.len());
    assert_eq!(reference["digest"], format!("sha256:{digest}"));
    assert_eq!(reference["annotations"]["io.containerd.image.name"], TAG);
    assert_eq!(
        reference["annotations"]["org.opencontainers.image.ref.name"],
        "trial"
    );
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&repos).unwrap(),
        json!({"localhost/depot-i0":{"trial":LAYER}})
    );
}

#[test]
fn rejects_a_change_in_each_metadata_document_before_signing() {
    use super::layout::{Sizes, check_metadata, expected_manifest, expected_references};

    let identity = sample();
    let manifest = expected_manifest(
        &members(),
        Sizes {
            config: 31,
            layer: 1024,
        },
    )
    .unwrap();
    let digest = MANIFEST.strip_prefix("blobs/sha256/").unwrap();
    let (index, repositories) = expected_references(&identity, digest, manifest.len()).unwrap();
    let files = [
        (MANIFEST, manifest.as_slice()),
        ("index.json", &index),
        ("repositories", &repositories),
        ("oci-layout", br#"{"imageLayoutVersion": "1.0.0"}"#),
    ];
    let verify = |changed| {
        check_metadata(&identity, MANIFEST, &manifest, |name| {
            let (_, bytes) = files.iter().find(|(path, _)| *path == name).unwrap();
            let mut observed = bytes.to_vec();
            if Some(name) == changed {
                observed[0] ^= 1;
            }
            Ok(observed)
        })
    };
    verify(None).unwrap();
    for (name, _) in files {
        assert!(verify(Some(name)).is_err(), "{name}");
    }
}

#[test]
fn legacy_configuration_agrees_with_the_local_trial() {
    let mut legacy = json!({
        "id": CONFIG, "os":"linux", "architecture":"arm64",
        "config":{"User":"65532:65532","Entrypoint":["/spwk-depot-gallery"]}
    });
    let check = |value: &serde_json::Value| {
        sample().check_legacy(&serde_json::to_vec(value).unwrap(), "linux/arm64")
    };
    check(&legacy).unwrap();
    for field in ["id", "architecture", "os", "config"] {
        let mut wrong = legacy.clone();
        wrong[field] = json!("invalid");
        assert!(check(&wrong).is_err());
    }
    legacy["config"]["User"] = json!("0");
    assert!(check(&legacy).is_err());
}

#[test]
fn compares_each_engine_with_the_saved_configuration() {
    let identity = sample();
    let startup = json!({"User":"65532:65532","Entrypoint":["/spwk-depot-gallery"]});
    let config = json!({
        "architecture": "amd64", "os": "linux", "config": startup,
        "rootfs": {"type":"layers","diff_ids":[identity.layer]}
    });
    let docker_id = format!("sha256:{CONFIG}");
    let mut inspect = json!([{
        "Id": docker_id, "RepoTags": [TAG],
        "Architecture":"amd64", "Os":"linux", "Config":startup,
        "RootFS":{"Type":"layers","Layers":[identity.layer]}
    }]);
    let platform = "linux/amd64";
    let raw = inspect.to_string();
    let encoded = config.to_string();
    identity.check_config(encoded.as_bytes(), platform).unwrap();
    identity.check_image(&raw, platform, &docker_id).unwrap();
    inspect[0]["Id"] = json!(CONFIG);
    identity
        .check_image(&inspect.to_string(), platform, CONFIG)
        .unwrap();
    assert!(
        identity
            .check_image(&raw, "linux/arm64", &docker_id)
            .is_err()
    );
    assert!(identity.check_image(&raw, platform, CONFIG).is_err());
    assert!(
        identity
            .check_image(&raw.replace(TAG, "unexpected"), platform, &docker_id)
            .is_err()
    );
    for (valid, invalid) in [
        ("linux", "windows"),
        ("65532:65532", "0:0"),
        ("amd64", "arm64"),
        ("/spwk-depot-gallery", "/bin/sh"),
        ("sha256:", "sha512:"),
    ] {
        let changed = encoded.replace(valid, invalid);
        assert!(identity.check_config(changed.as_bytes(), platform).is_err());
        assert!(
            identity
                .check_image(&raw.replace(valid, invalid), platform, &docker_id)
                .is_err()
        );
    }
}

#[test]
fn keeps_both_roles_isolated_and_runs_by_id_without_an_entrypoint_override() {
    for engine in [Engine::Docker, Engine::Podman] {
        for role in [Role::Gallery, Role::Preview] {
            let (profile, launch) = run::launch(role);
            let cmd = launch.create(engine, CONFIG, profile);
            let args: Vec<_> = cmd.get_args().map(|arg| arg.to_str().unwrap()).collect();
            assert!(args.contains(&"create"));
            assert!(!args.contains(&"--rm"));
            for flag in [
                "--pull=never",
                "--network=none",
                "--restart=no",
                "--read-only",
                "--cap-drop=ALL",
                "--security-opt=no-new-privileges",
                "--user=65532:65532",
                "--cgroupns=private",
                "--ipc=none",
                "--cpus=0.1",
                "--memory=64m",
                "--memory-swap=64m",
                "--pids-limit=16",
            ] {
                assert!(args.contains(&flag), "{flag}");
            }
            assert!(!args.iter().any(|arg| arg.starts_with("--entrypoint")));
            match role {
                Role::Gallery => {
                    assert!(args.ends_with(&[CONFIG, "--render", "de-DE-fitted.html"]));
                }
                Role::Preview => {
                    assert!(args.ends_with(&[CONFIG, "--limits-trial"]));
                    assert!(
                        args.contains(&"--tmpfs=/scratch:rw,nosuid,nodev,noexec,size=1m,mode=1777")
                    );
                    if engine == Engine::Podman {
                        assert!(args.contains(&"--annotation=run.oci.systemd.subgroup="));
                    }
                }
            }
        }
    }
}

#[test]
fn refuses_additional_gallery_records_and_modified_worker_reports() {
    assert!(run::verify(Role::Gallery, "H0-001").is_ok());
    for page in ["", "H0-002", "H0-001 H0-002"] {
        assert!(run::verify(Role::Gallery, page).is_err());
    }
    let report = run::REPORT;
    assert!(run::verify(Role::Preview, report).is_ok());
    for changed in [
        format!("{report}\n"),
        report.replace("disabled", "accepted"),
        report.replace("root=ro ", ""),
        report.repeat(2),
    ] {
        assert!(run::verify(Role::Preview, &changed).is_err());
    }
}

#[test]
fn installation_requires_success_from_the_engine_after_attach() {
    for role in [Role::Gallery, Role::Preview] {
        let (profile, _) = run::launch(role);
        let expected = profile.completion();
        assert!(expected.verify("single|exited:0:false").is_ok());
        assert_eq!(
            expected.verify("single|exited:0:true").is_ok(),
            matches!(role, Role::Preview)
        );
        for report in [
            "",
            "single|created:0:false",
            "single|running:0:false",
            "single|exited:1:false",
            "single|exited:137:false",
            "single|exited:137:true",
            "single|exited:0:",
            "single|exited:0:false\nsingle|exited:0:false",
        ] {
            assert!(expected.verify(report).is_err(), "{role:?} {report}");
        }
    }
}

#[test]
fn refuses_oversized_manifest_and_config_streams() {
    let limit = super::MAX_MEMBER_BYTES;
    let input = |size| std::io::Read::take(std::io::repeat(0), size);
    assert!(super::bounded_member(input(0)).is_err());
    assert!(super::bounded_member(input(limit)).is_ok());
    let mut large = input(limit * 2);
    assert!(super::bounded_member(&mut large).is_err());
    assert_eq!(large.limit(), limit - 1);
}
