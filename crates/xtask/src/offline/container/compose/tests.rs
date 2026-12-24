// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Simulated responses from the local inspection commands.

use super::{ExpectedState, Pair};

pub(super) const PROJECT: &str = "depot-i0-abcdef0123456789abcdef0123456789";
const LOCAL: &str = "--host=unix:///var/run/docker.sock";

pub(super) fn inputs() -> [String; 4] {
    [
        "a".repeat(64),
        format!("sha256:{}", "b".repeat(64)),
        "c".repeat(64),
        format!("sha256:{}", "d".repeat(64)),
    ]
}

pub(super) fn report(id: &str, image: &str) -> String {
    format!(
        "owned|single|no-healthcheck|no-added-groups|clear|blocked|{id}|{image}|\
         65532:65532|false|none|false|true|false|\
         no-new-privileges:true,|none|67108864|67108864|16|100000000|ready|private|ALL,|none|\n"
    )
}

#[test]
fn membership_brackets_read_only_checks_for_both_roles() {
    let [gallery, web, worker, media] = inputs();
    let pair = Pair::new(PROJECT, &gallery, &web, &worker, &media).unwrap();
    let mut calls = 0;
    pair.inspect(ExpectedState::Created, |command| {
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
                response.replace("no-healthcheck|", "extra|"),
                response.replace("no-added-groups|", "extra|"),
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
            let result = pair.inspect(ExpectedState::Created, |_| {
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

#[test]
fn only_the_exact_final_flag_selects_a_completed_gallery() {
    fn parse(flags: &[&str]) -> crate::CheckResult<ExpectedState> {
        super::gallery_state(flags.iter().map(std::ffi::OsString::from))
    }
    assert_eq!(parse(&[]).unwrap(), ExpectedState::Created);
    assert_eq!(
        parse(&["--after-gallery"]).unwrap(),
        ExpectedState::CLEAN_EXIT
    );
    for args in [
        &["--after-gallery", "--after-gallery"][..],
        &["--after-gallery", ""],
        &["--after-gallery "],
        &["--AFTER-GALLERY"],
        &[""],
    ] {
        assert!(parse(args).is_err());
    }
}

#[test]
fn the_worker_preflight_accepts_a_completed_gallery() {
    let [gallery, web, worker, media] = inputs();
    let pair = Pair::new(PROJECT, &gallery, &web, &worker, &media).unwrap();
    let members = format!("{gallery}\n{worker}\n");
    let mut replies = [
        members.clone(),
        report(&gallery, &web).replace("|ready|", "|exited:0:false|"),
        report(&worker, &media),
        members,
    ]
    .into_iter();
    pair.inspect(ExpectedState::CLEAN_EXIT, |command| {
        let arguments = command.get_args().collect::<Vec<_>>();
        if arguments[1] == "container" {
            let template = arguments[4].to_str().unwrap();
            let completed = arguments[5] == gallery.as_str();
            assert_eq!(
                template.contains(r#"(eq .State.Status "created")"#),
                !completed
            );
            assert_eq!(
                template.contains("{{.State.Status}}:{{.State.ExitCode}}:{{.State.OOMKilled}}"),
                completed
            );
            if completed {
                assert!(template.contains(r#"(eq .Path "/spwk-depot-gallery")"#));
                assert!(template.contains(r#"(eq (index .Args 1) "de-DE-fitted.html")}}"#));
            }
        }
        Ok(replies.next().unwrap())
    })
    .unwrap();
    assert!(replies.next().is_none());
}

#[test]
fn a_clean_exit_is_required_only_for_the_gallery_in_the_second_check() {
    let [gallery, web, worker, media] = inputs();
    let pair = Pair::new(PROJECT, &gallery, &web, &worker, &media).unwrap();
    let members = format!("{gallery}\n{worker}\n");
    let created = report(&gallery, &web);
    let exited = created.replace("|ready|", "|exited:0:false|");
    let waiting = report(&worker, &media);
    let started = waiting.replace("|ready|", "|exited:0:false|");
    let check = |state, first: &str, second: &str, last: &str| {
        let mut replies = [members.as_str(), first, second, last].into_iter();
        pair.inspect(state, |_| Ok(replies.next().unwrap().to_owned()))
    };
    let after = ExpectedState::CLEAN_EXIT;
    assert!(check(ExpectedState::Created, &exited, &waiting, &members).is_err());
    assert!(check(after, &created, &waiting, &members).is_err());
    assert!(check(after, &exited, &started, &members).is_err());
    assert!(check(after, &exited, &waiting, &format!("{worker}\n")).is_err());
    for field in ["no-healthcheck|", "no-added-groups|"] {
        let changed = waiting.replace(field, "extra|");
        assert!(check(after, &exited, &changed, &members).is_err());
    }
    for invalid in [
        "exited:1:false",
        "exited:0:true",
        "running:0:false",
        "created:0:false",
        "exited:0",
        "exited:0:false|ready",
        "unexpected",
        "",
    ] {
        let altered = created.replace("|ready|", &format!("|{invalid}|"));
        assert!(
            check(after, &altered, &waiting, &members).is_err(),
            "{invalid}"
        );
    }
    for invalid in [
        exited.replace("owned|", ""),
        exited.replace("no-healthcheck|", "extra|"),
        exited.replace("no-added-groups|", "extra|"),
        exited.replace("single|", "unexpected|"),
        exited.replace(&web, &media),
        exited.replace("private|", "unexpected|"),
    ] {
        assert!(check(after, &invalid, &waiting, &members).is_err());
    }
}
