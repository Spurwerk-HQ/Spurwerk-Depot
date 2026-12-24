// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Verify the disposable tool before starting it and before package inspection.

use std::process::Command;

use spwk_depot_container_check::api as container_check;

use super::{IMAGE, docker};
use crate::CheckResult;

pub(in crate::offline) fn create_command() -> Command {
    let mut command = docker();
    command.args([
        "create",
        "--pull=never",
        "--rm",
        "--network=none",
        "--user=999:999",
        "--read-only",
        "--cap-drop=ALL",
        "--security-opt=no-new-privileges",
        "--memory=64m",
        "--memory-swap=64m",
        "--cpus=1",
        "--pids-limit=16",
        "--tmpfs",
        "/work:rw,noexec,nosuid,nodev,size=1m,uid=999,gid=999,mode=0700",
        "--tmpfs",
        "/var/lib/postgresql:ro,noexec,nosuid,nodev,size=1m",
    ]);
    container_check::clear_proxies(&mut command);
    command.args(["--entrypoint=sleep", IMAGE.trim(), "120"]);
    command
}

const STATE: &str = concat!(
    "{{.ID}}|{{.State.Status}}|{{.State.Running}}|{{.RestartCount}}|",
    "{{.HostConfig.NetworkMode}}|{{.HostConfig.AutoRemove}}|",
    r#"{{if and (eq .Path "sleep") (eq (len .Args) 1) (eq (index .Args 0) "120")}}idle{{end}}"#,
);

pub(super) fn start(
    id: &str,
    mut query: impl FnMut(&mut Command) -> CheckResult<String>,
) -> CheckResult {
    let template = container_check::docker_preflight()
        + "{{.Image}}|"
        + container_check::DOCKER_MANIFEST
        + "|"
        + STATE;
    let inspect = || {
        let mut command = docker();
        command.args(["container", "inspect", "--format", &template, id]);
        command
    };
    verify(&query(&mut inspect())?, id, "created|false")?;
    if query(docker().args(["start", id]))?.strip_suffix('\n') != Some(id) {
        return Err("unexpected signing tool start result".into());
    }
    verify(&query(&mut inspect())?, id, "running|true")
}

fn verify(report: &str, id: &str, state: &str) -> CheckResult {
    let expected = format!("{id}|{state}|0|none|true|idle\n");
    let platform = container_check::postgres_platform(std::env::consts::ARCH)
        .ok_or("expected a reviewed signing tool platform")?;
    let (image, rest) = container_check::strip_preflight(report)
        .and_then(|fields| fields.split_once('|'))
        .ok_or("missing signing tool image or failed preflight")?;
    let (manifest, status) = rest
        .split_once('|')
        .ok_or("missing signing tool manifest field")?;
    if !platform.matches_docker(image, manifest) || status != expected {
        return Err("unexpected signing tool settings or failed preflight".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use spwk_depot_container_check::api as container_check;

    const HOST: &str = "--host=unix:///var/run/docker.sock";

    fn image() -> (container_check::PostgresPlatform, &'static str) {
        let platform =
            container_check::postgres_platform(std::env::consts::ARCH).expect("native image");
        let index = container_check::POSTGRES_IMAGE
            .trim()
            .split_once('@')
            .expect("pinned index")
            .1;
        (platform, index)
    }

    fn replies(id: &str) -> [String; 3] {
        let (platform, index) = image();
        inspection_replies(id, index, &format!("sha256:{}", platform.manifest))
    }

    fn inspection_replies(id: &str, reference: &str, manifest: &str) -> [String; 3] {
        let prefix =
            format!("no-healthcheck|no-added-groups|clear|blocked|{reference}|{manifest}|{id}");
        [
            format!("{prefix}|created|false|0|none|true|idle\n"),
            format!("{id}\n"),
            format!("{prefix}|running|true|0|none|true|idle\n"),
        ]
    }

    #[test]
    fn native_configuration_without_a_manifest_passes_both_inspections() {
        let id = "a".repeat(64);
        let (platform, _) = image();
        let config = format!("sha256:{}", platform.config);
        let mut responses = inspection_replies(&id, &config, "").into_iter();
        super::start(&id, |_| Ok(responses.next().expect("expected command")))
            .expect("native image");
        assert!(responses.next().is_none());
    }

    #[test]
    fn missing_image_evidence_stops_the_tool_before_package_inspection() {
        let id = "a".repeat(64);
        let (platform, index) = image();
        let identity = format!("{index}|sha256:{}|", platform.manifest);
        for rejected in [0, 2] {
            for substitute in [
                String::new(),
                format!("{index}||"),
                format!("{index}|sha256:{}|", platform.config),
                format!("unknown|sha256:{}|", platform.manifest),
                format!("{identity}{identity}"),
            ] {
                let mut responses = replies(&id);
                assert!(responses[rejected].contains(&identity));
                responses[rejected] = responses[rejected].replace(&identity, &substitute);
                let mut calls = 0;
                let mut removed = false;
                let result = super::super::with_started(
                    id.clone(),
                    |_| {
                        let response = responses[calls].clone();
                        calls += 1;
                        Ok(response)
                    },
                    |engine, target| {
                        assert_eq!(engine, crate::offline::Engine::Docker);
                        assert_eq!(target, id);
                        removed = true;
                        Ok(())
                    },
                    |_| -> crate::CheckResult { panic!("unexpected package inspection") },
                );
                assert!(
                    result.is_err(),
                    "accepted inspection {rejected} with {substitute}"
                );
                assert!(removed);
                assert_eq!(calls, rejected + 1);
            }
        }
    }

    #[test]
    fn inspect_the_same_tool_on_each_side_of_start() {
        let id = "a".repeat(64);
        let responses = replies(&id);
        let mut calls = 0;
        super::start(&id, |command| {
            assert_eq!(command.get_program(), "docker");
            let args: Vec<_> = command
                .get_args()
                .map(|arg| arg.to_str().unwrap())
                .collect();
            if calls == 1 {
                assert_eq!(args, [HOST, "start", &id]);
            } else {
                assert_eq!(args.len(), 6);
                assert_eq!(&args[..4], [HOST, "container", "inspect", "--format"]);
                let fields = args[4]
                    .strip_prefix(&container_check::docker_preflight())
                    .unwrap();
                assert!(fields.starts_with(
                    "{{.Image}}|{{with .ImageManifestDescriptor}}{{.Digest}}{{end}}|{{.ID}}|"
                ));
                assert!(!fields.contains("Env"));
                assert_eq!(args[5], id);
            }
            calls += 1;
            Ok(responses[calls - 1].clone())
        })
        .unwrap();
        assert_eq!(calls, responses.len());
    }

    #[test]
    fn remove_the_original_tool_after_each_command_failure() {
        let id = "a".repeat(64);
        let responses = replies(&id);
        for failure in 0..responses.len() {
            let mut calls = 0;
            let result = super::super::with_started(
                id.clone(),
                |_| {
                    let step = calls;
                    calls += 1;
                    if step == failure {
                        return Err("engine unavailable".into());
                    }
                    Ok(responses[step].clone())
                },
                |engine, target| {
                    assert_eq!(engine, crate::offline::Engine::Docker);
                    assert_eq!(target, id);
                    Err("removal failed".into())
                },
                |_| -> crate::CheckResult { panic!("unexpected package inspection") },
            );
            assert_eq!(calls, failure + 1);
            assert_eq!(
                result.unwrap_err().to_string(),
                "engine unavailable. Cleanup failed: removal failed"
            );
        }
    }

    #[test]
    fn stop_at_the_first_invalid_response() {
        let id = "a".repeat(64);
        let responses = replies(&id);
        for (index, response) in responses.iter().enumerate() {
            for invalid in [
                String::new(),
                response.replace(&id, &"b".repeat(64)),
                response.trim_end().to_owned(),
                format!(" {response}"),
                format!("\n{response}"),
                format!("{response}\n"),
                response.replace('\n', "\r\n"),
                format!("{response}|extra"),
                response.replace("clear|blocked|", "blocked|blocked|"),
                response.replace("clear|blocked|", "clear|clear|"),
                response.replace("clear|blocked|", ""),
                response.replace("no-healthcheck|", "extra|"),
                response.replace("no-healthcheck|", ""),
                response.replace("no-added-groups|", "extra|"),
                response.replace("no-added-groups|", ""),
                response.replace("|0|", "|1|"),
                response.replace("|none|", "|bridge|"),
                response.replace("|true|idle", "|false|idle"),
                response.replace("|false|0", "|true|0"),
                response.replace("|true|0", "|false|0"),
                response.replace("idle", ""),
                responses[2 - index].clone(),
            ] {
                if invalid == *response {
                    continue;
                }
                let mut calls = 0;
                let result = super::start(&id, |_| {
                    let reply = if calls == index {
                        &invalid
                    } else {
                        &responses[calls]
                    };
                    calls += 1;
                    Ok(reply.clone())
                });
                assert!(result.is_err());
                assert_eq!(calls, index + 1);
            }
        }
    }
}
