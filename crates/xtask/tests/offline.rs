// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Deployment boundaries of the offline I0 Compose example.

use std::error::Error;
use std::fs;
use std::path::Path;

use serde_json::{Value, json};

fn services() -> Result<Value, Box<dyn Error>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/compose.i0.json");
    let bytes = fs::read(path)?;
    let mut document: Value = serde_json::from_slice(&bytes)?;
    let fields = document
        .as_object_mut()
        .ok_or("expected a Compose object")?;
    let roles = fields.remove("services").ok_or("missing services")?;
    if !fields.is_empty() || roles.as_object().is_none_or(|map| map.len() != 2) {
        return Err("only two isolated services are allowed".into());
    }
    Ok(roles)
}

#[test]
fn uses_separate_required_images_and_fixed_probe_arguments() {
    let roles = services().expect("two isolated services");
    for (role, variable, arguments) in [
        (
            "gallery",
            "SPWK_I0_GALLERY",
            json!(["--render", "de-DE-fitted.html"]),
        ),
        (
            "worker",
            "SPWK_I0_WORKER",
            json!(["10000", "100000", "67108864", "16"]),
        ),
    ] {
        let image = roles[role]["image"]
            .as_str()
            .expect("required image reference");
        assert_eq!(
            image,
            format!("${{{variable}:?Verified local image required}}")
        );
        assert_eq!(roles[role]["command"], arguments);
    }
}

const PROXY_NAMES: [&str; 5] = [
    "http_proxy",
    "https_proxy",
    "ftp_proxy",
    "all_proxy",
    "no_proxy",
];

fn clears_only_proxies(settings: &Value) -> bool {
    let Some(entries) = settings.as_object() else {
        return false;
    };
    entries.len() == PROXY_NAMES.len() * 2
        && PROXY_NAMES.iter().all(|name| {
            let empty = |key: &str| entries.get(key).and_then(Value::as_str) == Some("");
            empty(name) && empty(&name.to_ascii_uppercase())
        })
}

#[test]
fn neither_service_can_inherit_proxy_settings() {
    let roles = services().expect("two isolated services");
    for role in ["gallery", "worker"] {
        let settings = &roles[role]["environment"];
        assert!(clears_only_proxies(settings), "{role}");
        for key in settings.as_object().unwrap().keys() {
            let mut altered = settings.clone();
            altered.as_object_mut().unwrap().remove(key);
            assert!(!clears_only_proxies(&altered));
            for value in [Value::Null, json!("inherited")] {
                altered[key] = value;
                assert!(!clears_only_proxies(&altered));
            }
        }
    }
}

#[test]
fn both_probes_require_the_reviewed_offline_limits() {
    for service in services()
        .expect("two isolated services")
        .as_object_mut()
        .unwrap()
        .values_mut()
    {
        let settings = service.as_object_mut().unwrap();
        settings.remove("image").unwrap();
        settings.remove("command").unwrap();
        settings.remove("environment").unwrap();
        assert_eq!(
            *service,
            json!({
                "pull_policy": "never",
                "restart": "no",
                "network_mode": "none",
                "ipc": "none",
                "user": "65532:65532",
                "read_only": true,
                "cap_drop": ["ALL"],
                "security_opt": ["no-new-privileges:true"],
                "cgroup": "private",
                "cpus": 0.1,
                "mem_limit": "64m",
                "memswap_limit": "64m",
                "pids_limit": 16
            })
        );
    }
}
