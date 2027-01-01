// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Offline checks for the script-free coupling length control.

use crate::catalogue::Language;
use crate::length_form::{self, Action};

#[test]
fn keyboard_corrections_match_the_script_free_response_in_both_languages() {
    for language in Language::ALL {
        let form = length_form::render(language, None).unwrap();
        assert!(form.contains(r#"id="step-error" class="feedback error" role="status" hidden"#));
        for (field, input) in [
            ("syntax", "bad"),
            ("range", "0"),
            ("zero", "1/0"),
            ("inexact", "1/3 in"),
            ("limit", "18446744073709551616"),
        ] {
            let response = length_form::render(language, Some((Action::Check, input))).unwrap();
            let prefix = format!(r#"data-{field}=""#);
            let (_, rest) = form.split_once(&prefix).unwrap();
            let (message, _) = rest.split_once('"').unwrap();
            assert_ne!(message, "");
            let (_, icon) = response.split_once("<svg").expect("inline error symbol");
            let (root, _) = icon.split_once('>').expect("complete SVG start tag");
            assert!(root.contains(r#"xmlns="http://www.w3.org/2000/svg""#));
            assert!(root.contains(r#"aria-hidden="true""#));
            assert!(response.contains(&format!("</svg> {message}</p>")));
        }
    }
}

#[test]
fn transport_refuses_truncation_and_keeps_correctable_overlength_edits() {
    let check = |bytes: &[u8]| length_form::response(Language::English, "check", bytes);
    for size in [65, 256] {
        let input = "1".repeat(size);
        let html = check(input.as_bytes()).unwrap();
        assert!(html.contains(&format!(r#"value="{input}""#)));
        assert!(html.contains(r#"aria-invalid="true""#));
    }
    assert!(check(&[b'1'; 257]).is_err());
    assert!(check(b"42\n").is_err());
    assert!(check(&[0xff]).is_err());
    assert!(length_form::response(Language::German, "invalid", "42".as_bytes()).is_err());
}

#[test]
fn the_field_accepts_exact_lengths_and_steps_from_the_unrounded_value() {
    for language in Language::ALL {
        let local = |s: &str| match language {
            Language::English => s.to_owned(),
            Language::German => s.replace('.', ","),
        };
        let initial = length_form::render(language, None).unwrap();
        assert_eq!(initial.matches("<button ").count(), 5);
        assert!(initial.contains(r#"method="post""#));
        assert!(!initial.contains("aria-invalid"));
        for (input, action, result) in [
            ("208.125 mm", Action::Check, "208.125"),
            ("4294967.295", Action::More, "4294967.395"),
            ("999999999.899", Action::More, "999999999.999"),
            ("999999998.999", Action::PageUp, "999999999.999"),
            ("999999999.999", Action::PageDown, "999999998.999"),
            ("1 in", Action::Check, "25.4"),
            ("1.2500 in", Action::Check, "31.75"),
            ("3/4 in", Action::More, "19.15"),
            ("3/4 in", Action::Check, "19.05"),
            ("208.125", Action::Less, "208.025"),
            ("208.125", Action::More, "208.225"),
            ("208.125", Action::PageDown, "207.125"),
            ("208.125", Action::PageUp, "209.125"),
        ] {
            let html = length_form::render(language, Some((action, &local(input)))).unwrap();
            let expected = local(result);
            let source = local(if matches!(action, Action::Check) {
                input
            } else {
                result
            });
            assert!(html.contains(&format!(r#"value="{source}""#)), "{source}");
            assert!(!html.contains("aria-invalid"));
            assert!(!html.contains("<script"));
            assert!(
                html.replace(['\u{2068}', '\u{2069}'], "")
                    .contains(&format!("{expected} mm"))
            );
        }
    }
}

#[test]
fn the_upper_limit_is_localised_and_a_failed_step_keeps_the_input() {
    for (language, limit) in [
        (Language::English, "999999999.999"),
        (Language::German, "999999999,999"),
    ] {
        for (action, input) in [
            (Action::More, limit),
            (Action::PageUp, limit),
            (Action::Check, "1000000000"),
        ] {
            let html = length_form::render(language, Some((action, input))).expect("length form");
            assert!(html.contains(&format!(r#"value="{input}""#)));
            assert!(html.contains(r#"aria-invalid="true""#));
            let (_, result) = html.split_once(r#"id="result""#).expect("visible error");
            let (message, _) = result.split_once("</p>").expect("error paragraph");
            assert!(message.contains(&format!("{limit} mm")));
        }
    }
}

#[test]
fn a_failed_check_or_step_preserves_the_edit_and_links_the_correction() {
    for (input, action) in [
        ("1/3 in", Action::Check),
        ("1/0", Action::More),
        ("0.1", Action::Less),
        ("999999999.999", Action::PageUp),
        ("-1", Action::Check),
        ("1,2 mm", Action::Check),
    ] {
        let html = length_form::render(Language::English, Some((action, input))).unwrap();
        assert!(html.contains(&format!(r#"value="{input}""#)));
        assert!(html.contains(r#"aria-invalid="true""#));
        assert!(html.contains(r#"aria-describedby="hint result""#));
        assert!(html.contains(r#"id="result""#));
        assert!(!html.contains("placed.html"));
    }
    let html = length_form::render(Language::German, Some((Action::Check, "<b>\"&"))).unwrap();
    assert!(html.contains(r#"value="&lt;b&gt;&quot;&amp;""#));
    assert!(!html.contains("<b>"));
}
