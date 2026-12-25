// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Shared start conditions for Docker and rootless Podman trials.

use std::process::Command;

pub use crate::postgres::{
    DOCKER_MANIFEST, IMAGE as POSTGRES_IMAGE, Platform as PostgresPlatform,
    platform as postgres_platform,
};

const PROXY_NAMES: [&str; 5] = [
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "FTP_PROXY",
    "ALL_PROXY",
    "NO_PROXY",
];

/// Adds empty upper- and lower-case proxy assignments to a container command.
pub fn clear_proxies(command: &mut Command) {
    for proxy in PROXY_NAMES {
        command.arg(format!("--env={proxy}="));
        command.arg(format!("--env={}=", proxy.to_ascii_lowercase()));
    }
}

/// Projects Docker health, supplementary group and proxy decisions without their values.
#[must_use]
pub fn docker_preflight() -> String {
    preflight(".HostConfig.Annotations")
}

/// Projects Podman health, supplementary group and proxy decisions without their values.
#[must_use]
pub fn podman_preflight() -> String {
    preflight(".Config.Annotations")
}

fn preflight(annotations: &str) -> String {
    const HEALTH: &str = "{{if .Config.Healthcheck}}extra{{else}}no-healthcheck{{end}}|";
    const GROUPS: &str =
        "{{if or .HostConfig.GroupAdd $inherit}}extra{{else}}no-added-groups{{end}}|";
    [
        HEALTH,
        "{{$inherit := false}}{{range $key, $_ := ",
        annotations,
        r#"}}{{if eq $key "run.oci.keep_original_groups"}}{{$inherit = true}}{{end}}{{end}}"#,
        GROUPS,
        &proxy_projection(),
    ]
    .concat()
}

#[must_use]
fn proxy_projection() -> String {
    let names = PROXY_NAMES.map(|name| format!("{name:?}")).join(" ");
    let verdict = |source: &str| {
        [
            "{{$blocked := false}}{{range ",
            source,
            r#"}}{{$key := index (split . "=") 0}}{{if and (eq (upper $key) "#,
            &names,
            r#") (ne . (print $key "="))}}{{$blocked = true}}{{end}}{{end}}"#,
            "{{if $blocked}}blocked{{else}}clear{{end}}|",
        ]
        .concat()
    };
    // Empty entries on either side must not hide a mixed-case assignment.
    let control = r#"(split "HTTP_PROXY=|Http_Proxy=synthetic=value|http_proxy=" "|")"#;
    verdict(".Config.Env") + &verdict(control)
}

/// Requires absent health checks and group additions, clear proxies and a blocked control.
#[must_use]
pub fn strip_preflight(report: &str) -> Option<&str> {
    report.strip_prefix("no-healthcheck|no-added-groups|clear|blocked|")
}

#[cfg(test)]
mod tests {
    #[test]
    fn require_a_group_decision_before_returning_the_payload() {
        for verdict in ["", "extra|", "no-added-groups|no-added-groups|"] {
            let report = format!("no-healthcheck|{verdict}clear|blocked|remaining");
            assert!(super::strip_preflight(&report).is_none());
        }
        let valid = "no-healthcheck|no-added-groups|clear|blocked|remaining";
        assert_eq!(super::strip_preflight(valid), Some("remaining"));
    }

    #[test]
    fn require_evidence_that_no_health_check_is_configured() {
        let decision = "{{if .Config.Healthcheck}}extra{{else}}no-healthcheck{{end}}|";
        for template in [super::docker_preflight(), super::podman_preflight()] {
            assert!(template.starts_with(decision));
            assert_eq!(template.matches(".Config.Healthcheck").count(), 1);
        }
        for verdict in ["", "extra|", "no-healthcheck|no-healthcheck|"] {
            let report = format!("{verdict}no-added-groups|clear|blocked|remaining");
            assert!(super::strip_preflight(&report).is_none());
        }
    }

    #[test]
    fn both_engines_check_the_annotation_key_even_with_an_empty_value() {
        for (template, path) in [
            (super::docker_preflight(), ".HostConfig.Annotations"),
            (super::podman_preflight(), ".Config.Annotations"),
        ] {
            let expected = [
                "{{$inherit := false}}{{range $key, $_ := ",
                path,
                r#"}}{{if eq $key "run.oci.keep_original_groups"}}"#,
                "{{$inherit = true}}{{end}}{{end}}",
                "{{if or .HostConfig.GroupAdd $inherit}}extra{{else}}no-added-groups{{end}}|",
            ]
            .concat();
            assert!(template.contains(&expected));
            assert_eq!(template.matches(".HostConfig.GroupAdd").count(), 1);
            assert_eq!(template.matches(".Annotations").count(), 1);
        }
    }

    #[test]
    fn only_verdicts_leave_the_inspection_template() {
        let check = super::proxy_projection();
        let predicate = concat!(
            r#"{{$key := index (split . "=") 0}}{{if and (eq (upper $key) "#,
            r#""HTTP_PROXY" "HTTPS_PROXY" "FTP_PROXY" "ALL_PROXY" "NO_PROXY") "#,
            r#"(ne . (print $key "="))}}{{$blocked = true}}{{end}}{{end}}"#,
            "{{if $blocked}}blocked{{else}}clear{{end}}|",
        );
        let sources = [
            "{{$blocked := false}}{{range .Config.Env}}",
            concat!(
                r#"{{$blocked := false}}{{range (split "#,
                r#""HTTP_PROXY=|Http_Proxy=synthetic=value|http_proxy=" "|")}}"#,
            ),
            "",
        ];
        assert!(check.split(predicate).eq(sources));
    }
}
