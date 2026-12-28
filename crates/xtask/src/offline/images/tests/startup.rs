// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Startup metadata for both native probes before signing and after loading.

use serde_json::{Value, json};

use super::{CONFIG, TAG, sample};
use crate::offline::images::{Role, USER};

const PLATFORM: &str = "linux/amd64";
const CREATED: &str = "2026-01-01T12:00:00.123456789Z";

fn accepts(role: Role, mut metadata: Value) -> [bool; 3] {
    let mut identity = sample();
    identity.role = role;
    metadata["created"] = json!(CREATED);
    metadata["history"] = json!([{"created": CREATED}]);
    metadata["id"] = json!(CONFIG);
    metadata["os"] = json!("linux");
    metadata["architecture"] = json!("amd64");
    metadata["rootfs"] = json!({"type":"layers","diff_ids":[identity.layer]});
    let encoded = serde_json::to_vec(&metadata).unwrap();
    metadata["Id"] = json!(CONFIG);
    metadata["RepoTags"] = json!([TAG]);
    metadata["Config"] = metadata.as_object_mut().unwrap().remove("config").unwrap();
    [
        identity.check_config(&encoded, PLATFORM).is_ok(),
        identity.check_legacy(&encoded, PLATFORM).is_ok(),
        identity
            .check_image(&json!([metadata]).to_string(), PLATFORM, CONFIG)
            .is_ok(),
    ]
}

fn minimal(role: Role) -> Value {
    json!({"config": {"User":USER,"Entrypoint":[format!("/{}",role.executable())]}})
}

#[test]
fn accepts_empty_engine_defaults_for_each_role() {
    for role in [Role::Gallery, Role::Preview] {
        let mut document = minimal(role);
        assert_eq!(accepts(role, document.clone()), [true; 3]);
        let mut defaults = json!({
            "Hostname":"","Domainname":"","User":"","AttachStdin":false,
            "AttachStdout":false,"AttachStderr":false,"Tty":false,"OpenStdin":false,
            "StdinOnce":false,"Env":null,"Cmd":null,"Image":"","Volumes":null,
            "WorkingDir":"","Entrypoint":null,"OnBuild":null,"Labels":null
        });
        document["container_config"] = defaults.clone();
        defaults["User"] = json!(USER);
        defaults["Entrypoint"] = document["config"]["Entrypoint"].take();
        document["config"] = defaults;
        assert_eq!(accepts(role, document.clone()), [true; 3]);
        document["config"]["Cmd"] = json!([]);
        document["config"]["Volumes"] = json!({});
        assert_eq!(accepts(role, document), [true; 3]);
    }
}

#[test]
fn refuses_image_commands_and_side_effects_in_each_view() {
    for role in [Role::Gallery, Role::Preview] {
        for field in ["config", "container_config"] {
            for (key, value) in [
                ("Cmd", json!(["extra"])),
                ("Healthcheck", json!({"Test":["CMD","/extra"]})),
                ("healthcheck", json!({"Test":["CMD","/extra"]})),
                ("Shell", json!(["/extra"])),
                ("OnBuild", json!(["RUN /extra"])),
                ("Env", json!(["EXAMPLE=1"])),
                ("Volumes", json!({"/data":{}})),
                ("ExposedPorts", json!({"8000/tcp":{}})),
                ("WorkingDir", json!("/data")),
                ("OpenStdin", json!(true)),
                ("AttachStdin", json!(true)),
                ("AttachStdout", json!(true)),
                ("AttachStderr", json!(true)),
                ("Tty", json!(true)),
                ("StdinOnce", json!(true)),
                ("Hostname", json!("example")),
                ("Domainname", json!("example.invalid")),
                ("Image", json!("extra")),
                ("Labels", json!({"extra":"label"})),
            ] {
                let mut document = minimal(role);
                document[field][key] = value;
                assert_eq!(
                    accepts(role, document),
                    [false; 3],
                    "{role:?} {field} {key}"
                );
            }
        }
    }
}

#[test]
fn rejects_a_second_entry_point_in_docker_metadata() {
    let mut document = minimal(Role::Gallery);
    document["container_config"] = json!({"Entrypoint":["/extra"]});
    assert_eq!(accepts(Role::Gallery, document), [false; 3]);
}

#[test]
fn refuses_the_separate_podman_health_check() {
    let mut document = minimal(Role::Preview);
    document["Healthcheck"] = json!({"Test":["CMD","/extra"]});
    assert!(!accepts(Role::Preview, document)[2]);
}

#[test]
fn legacy_configuration_agrees_with_the_local_trial() {
    let mut legacy = json!({
        "id": CONFIG, "os":"linux", "architecture":"arm64",
        "config":{"User":"65532:65532","Entrypoint":["/spwk-depot-gallery"]}
    });
    let check =
        |value: &Value| sample().check_legacy(&serde_json::to_vec(value).unwrap(), "linux/arm64");
    check(&legacy).unwrap();
    for field in ["id", "architecture", "os", "config"] {
        let mut wrong = legacy.clone();
        wrong[field] = json!("invalid");
        assert!(check(&wrong).is_err());
    }
    legacy["config"]["User"] = json!("0");
    assert!(check(&legacy).is_err());
}

fn saved_config(created: &str) -> Value {
    json!({
        "architecture": "amd64", "os": "linux",
        "config": minimal(Role::Gallery)["config"],
        "rootfs": {"type":"layers","diff_ids":[sample().layer]},
        "created": created, "history": [{"created":created}]
    })
}

#[test]
fn saved_import_requires_one_matching_history_timestamp() {
    let identity = sample();
    let document = saved_config(CREATED);
    let check = |value: &Value| {
        identity.check_config(&serde_json::to_vec(value).expect("fixture"), PLATFORM)
    };
    check(&document).expect("saved import");
    for history in [
        json!([]),
        json!([{}]),
        json!([{"created":"2026-01-01T12:00:00.12345678Z"}]),
        json!([document["history"][0], document["history"][0]]),
    ] {
        let mut changed = document.clone();
        changed["history"] = history;
        assert!(
            check(&changed).is_err(),
            "accepted unrelated import history"
        );
    }
    assert!(check(&saved_config("")).is_err());
}

#[test]
fn shortening_both_import_timestamps_removes_two_bytes() {
    let identity = sample();
    let measure = |created| {
        let encoded = serde_json::to_vec(&saved_config(created)).expect("fixture");
        assert_eq!(
            identity
                .check_config(&encoded, PLATFORM)
                .expect("timestamp"),
            created.len()
        );
        encoded.len()
    };
    assert_eq!(
        measure(CREATED),
        measure("2026-01-01T12:00:00.12345678Z") + 2
    );
}

#[test]
fn compares_each_engine_with_the_saved_configuration() {
    let identity = sample();
    let startup = json!({"User":"65532:65532","Entrypoint":["/spwk-depot-gallery"]});
    let config = saved_config(CREATED);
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
