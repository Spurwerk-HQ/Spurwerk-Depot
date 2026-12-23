// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Proxy isolation for Docker and rootless Podman trials.

use std::process::Command;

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

/// Builds an inspection template emitting only the proxy and control verdicts.
#[must_use]
pub fn proxy_projection() -> String {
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

/// Returns the remaining fields only for a clear environment and a blocked control.
#[must_use]
pub fn strip_proxy_clearance(report: &str) -> Option<&str> {
    report.strip_prefix("clear|blocked|")
}

#[cfg(test)]
mod tests {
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
