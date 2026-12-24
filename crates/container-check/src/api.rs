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

/// Projects only the health check, proxy and control decisions from the engine.
#[must_use]
pub fn preflight_projection() -> String {
    const HEALTH: &str = "{{if .Config.Healthcheck}}extra{{else}}no-healthcheck{{end}}|";
    String::from(HEALTH) + &proxy_projection()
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

/// Requires an absent health check, a clear proxy environment and a blocked control.
#[must_use]
pub fn strip_preflight(report: &str) -> Option<&str> {
    report.strip_prefix("no-healthcheck|clear|blocked|")
}

#[cfg(test)]
mod tests {
    #[test]
    fn require_evidence_that_no_health_check_is_configured() {
        let template = super::preflight_projection();
        let decision = "{{if .Config.Healthcheck}}extra{{else}}no-healthcheck{{end}}|";
        assert!(template.starts_with(decision));
        assert_eq!(template.matches(".Config.Healthcheck").count(), 1);
        for verdict in ["", "extra|", "no-healthcheck|no-healthcheck|"] {
            let report = format!("{verdict}clear|blocked|remaining");
            assert!(super::strip_preflight(&report).is_none());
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
