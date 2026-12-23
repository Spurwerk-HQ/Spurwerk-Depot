// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Read-only verification of the two stopped Compose probes on hosted Linux.

use std::ffi::OsString;
use std::process::Command;

use super::super::images::{self, Case};
use super::super::{Engine, docker, raw_output, require_host};
use crate::CheckResult;

const USAGE: &str = concat!(
    "usage: cargo xtask inspect-compose <project> ",
    "<gallery-id> <gallery-image> <worker-id> <worker-image>"
);

pub(crate) fn inspect_pair(args: impl Iterator<Item = OsString>) -> CheckResult {
    let mut args = args.map(OsString::into_string);
    let inputs: [_; 5] = std::array::from_fn(|_| args.next().and_then(Result::ok));
    let [
        Some(project),
        Some(gallery),
        Some(web),
        Some(worker),
        Some(media),
    ] = inputs
    else {
        return Err(USAGE.into());
    };
    if args.next().is_some() {
        return Err(USAGE.into());
    }
    let pair = Pair::new(&project, &gallery, &web, &worker, &media)?;
    require_host(Engine::Docker)?;
    pair.inspect(raw_output)
}

struct Probe<'a> {
    id: &'a str,
    image: &'a str,
}

impl<'a> Probe<'a> {
    fn new(id: &'a str, image: &'a str) -> CheckResult<Self> {
        images::validate_id(id)?;
        images::sha256_digest(image)?;
        Ok(Self { id, image })
    }
}

struct Pair<'a> {
    project: &'a str,
    gallery: Probe<'a>,
    worker: Probe<'a>,
}

impl<'a> Pair<'a> {
    fn new(
        project: &'a str,
        gallery: &'a str,
        web: &'a str,
        worker: &'a str,
        media: &'a str,
    ) -> CheckResult<Self> {
        let suffix = project
            .strip_prefix("depot-i0-")
            .ok_or("expected an I0 project")?;
        if suffix.len() != 32
            || !suffix
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        {
            return Err("expected the lower-case project identifier".into());
        }
        if gallery == worker || web == media {
            return Err("the two probes require distinct containers and images".into());
        }
        Ok(Self {
            project,
            gallery: Probe::new(gallery, web)?,
            worker: Probe::new(worker, media)?,
        })
    }

    fn inspect(&self, mut query: impl FnMut(&mut Command) -> CheckResult<String>) -> CheckResult {
        let members = || {
            let mut list = docker();
            // A third matching ID is sufficient to disprove exclusive membership.
            list.args([
                "ps",
                "--all",
                "--quiet",
                "--no-trunc",
                "--last=3",
                "--filter",
            ])
            .arg(format!("label=com.docker.compose.project={}", self.project));
            list
        };
        self.check_members(&query(&mut members())?)?;
        for (service, case, probe) in [
            ("gallery", Case::Gallery, &self.gallery),
            ("worker", Case::Cpu, &self.worker),
        ] {
            let (profile, launch) = images::launch(case);
            let template =
                ownership(self.project, service) + &super::projection(Engine::Docker, launch)?;
            let report =
                query(docker().args(["container", "inspect", "--format", &template, probe.id]))?;
            let body = report
                .strip_prefix("owned|")
                .ok_or("unexpected Compose ownership")?;
            super::verify(Engine::Docker, probe.id, probe.image, profile, body)?;
        }
        self.check_members(&query(&mut members())?)
    }

    fn check_members(&self, listing: &str) -> CheckResult {
        let gallery = self.gallery.id;
        let worker = self.worker.id;
        let ids = listing
            .strip_suffix('\n')
            .and_then(|line| line.split_once('\n'));
        if ids != Some((gallery, worker)) && ids != Some((worker, gallery)) {
            return Err("expected exactly the two selected Compose containers".into());
        }
        Ok(())
    }
}

fn ownership(project: &str, service: &str) -> String {
    format!(
        concat!(
            "{{{{range $key, $_ := .Config.Labels}}}}",
            r#"{{{{if eq $key "com.docker.compose.hook"}}}}"#,
            "hook|{{{{end}}}}{{{{end}}}}",
            r#"{{{{if and (eq (index .Config.Labels "com.docker.compose.project") {:?}) "#,
            r#"(eq (index .Config.Labels "com.docker.compose.service") {:?}) "#,
            r#"(eq (index .Config.Labels "com.docker.compose.container-number") "1") "#,
            r#"(eq (index .Config.Labels "com.docker.compose.oneoff") "False")"#,
            "}}}}owned|{{{{end}}}}",
        ),
        project, service,
    )
}

#[cfg(test)]
mod tests {
    use super::Pair;

    const PROJECT: &str = "depot-i0-abcdef0123456789abcdef0123456789";
    const LOCAL: &str = "--host=unix:///var/run/docker.sock";

    fn inputs() -> [String; 4] {
        [
            "a".repeat(64),
            format!("sha256:{}", "b".repeat(64)),
            "c".repeat(64),
            format!("sha256:{}", "d".repeat(64)),
        ]
    }

    fn report(id: &str, image: &str) -> String {
        format!(
            "owned|single|clear|blocked|{id}|{image}|65532:65532|false|none|false|true|false|\
             no-new-privileges:true,|none|67108864|67108864|16|100000000|ready|private|ALL,|none|\n"
        )
    }

    #[test]
    fn membership_brackets_read_only_checks_for_both_roles() {
        let [gallery, web, worker, media] = inputs();
        let pair = Pair::new(PROJECT, &gallery, &web, &worker, &media).unwrap();
        let mut calls = 0;
        pair.inspect(|command| {
            assert_eq!(command.get_program(), "docker");
            let args = command
                .get_args()
                .map(|arg| arg.to_str().unwrap())
                .collect::<Vec<_>>();
            calls += 1;
            assert_eq!(args[0], LOCAL);
            if matches!(calls, 1 | 4) {
                assert_eq!(
                    &args[1..],
                    [
                        "ps",
                        "--all",
                        "--quiet",
                        "--no-trunc",
                        "--last=3",
                        "--filter",
                        &format!("label=com.docker.compose.project={PROJECT}")
                    ]
                );
                return if calls == 1 {
                    Ok(format!("{worker}\n{gallery}\n"))
                } else {
                    Ok(format!("{gallery}\n{worker}\n"))
                };
            }
            assert_eq!(args.len(), 6);
            assert_eq!(&args[1..4], ["container", "inspect", "--format"]);
            let (role, id, image, path) = match calls {
                2 => ("gallery", &gallery, &web, "/spwk-depot-gallery"),
                3 => ("worker", &worker, &media, "/spwk-depot-preview-probe"),
                _ => panic!("unexpected Docker query"),
            };
            assert_eq!(args[5], id);
            for expected in [
                &format!(r#""com.docker.compose.project") "{PROJECT}""#),
                &format!(r#""com.docker.compose.service") "{role}""#),
                r#""com.docker.compose.container-number") "1""#,
                r#""com.docker.compose.oneoff") "False""#,
                concat!(
                    "{{range $key, $_ := .Config.Labels}}",
                    r#"{{if eq $key "com.docker.compose.hook"}}hook|{{end}}{{end}}"#,
                ),
                "{{if and ",
                "}}owned|{{end}}",
                path,
            ] {
                assert!(args[4].contains(expected));
            }
            Ok(report(id, image))
        })
        .unwrap();
        assert_eq!(calls, 4);
    }

    #[test]
    fn reject_ambiguous_projects_and_reused_or_malformed_identities() {
        let [gallery, web, worker, media] = inputs();
        for project in [
            "",
            "other",
            &PROJECT.to_uppercase(),
            &format!("{PROJECT}0"),
            PROJECT.strip_suffix('9').unwrap(),
            &PROJECT.replace('a', "{"),
        ] {
            assert!(Pair::new(project, &gallery, &web, &worker, &media).is_err());
        }
        for bad in [
            "",
            &web,
            gallery.strip_suffix('a').unwrap(),
            &gallery.to_uppercase(),
            "--all",
        ] {
            assert!(Pair::new(PROJECT, bad, &web, &worker, &media).is_err());
            assert!(Pair::new(PROJECT, &gallery, &web, bad, &media).is_err());
        }
        for bad in [
            "",
            &gallery,
            web.strip_suffix('b').unwrap(),
            &web.to_uppercase(),
            "repo:tag",
        ] {
            assert!(Pair::new(PROJECT, &gallery, bad, &worker, &media).is_err());
            assert!(Pair::new(PROJECT, &gallery, &web, &worker, bad).is_err());
        }
        assert!(Pair::new(PROJECT, &gallery, &web, &gallery, &media).is_err());
        assert!(Pair::new(PROJECT, &gallery, &web, &worker, &web).is_err());
    }

    #[test]
    fn refuse_extra_or_replaced_members_before_and_after_inspection() {
        let [gallery, web, worker, media] = inputs();
        let pair = Pair::new(PROJECT, &gallery, &web, &worker, &media).unwrap();
        let list = format!("{gallery}\n{worker}\n");
        let extra = "e".repeat(64);
        let replies = [
            list.clone(),
            report(&gallery, &web),
            report(&worker, &media),
            list.clone(),
        ];
        for (index, response) in replies.iter().enumerate() {
            let alternatives = if matches!(index, 0 | 3) {
                vec![
                    format!("{list}{extra}\n"),
                    format!("{gallery}\n"),
                    format!("{gallery}\n{gallery}\n"),
                    format!("{worker}\n{extra}\n"),
                ]
            } else {
                vec![
                    response.replace("owned|", ""),
                    format!("hook|{response}"),
                    response.replace("ready", "unexpected"),
                    response.replace("clear|blocked", "blocked|blocked"),
                    response.replace("67108864", "0"),
                    response.replace(
                        if index == 1 { &web } else { &media },
                        &format!("sha256:{extra}"),
                    ),
                    replies[3 - index].clone(),
                ]
            };
            for replacement in alternatives
                .into_iter()
                .chain([String::new(), response.trim_end().to_owned()])
            {
                let mut calls = 0;
                let result = pair.inspect(|_| {
                    let step = calls;
                    calls += 1;
                    if step != index {
                        return Ok(replies[step].clone());
                    }
                    if replacement.is_empty() {
                        return Err("docker failure".into());
                    }
                    Ok(replacement.clone())
                });
                assert!(result.is_err());
                assert_eq!(calls, index + 1);
            }
        }
    }
}
