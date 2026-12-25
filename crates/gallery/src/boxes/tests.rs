// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The manual and keyboard routes accept only a complete trial label.

use super::{Language, read_entry, render};

const KEYBOARD: &str = "04270361589204617385";

#[test]
fn keyboard_pages_need_only_local_html_and_css() {
    for language in Language::ALL {
        let mode = super::Mode::Static(super::Sheets::Keyboard);
        for entry in [None, Some(KEYBOARD)] {
            let page = super::lookup(language, entry, mode).unwrap();
            assert!(page.contains(&format!(r#"pattern="H0-017|{KEYBOARD}""#)));
            assert!(page.contains("default-src 'none'"));
            assert!(page.contains("form-action 'self'"));
            assert!(page.contains(&format!(
                r#"action="{}-review.html#result""#,
                language.tag()
            )));
            for absent in [
                "<script",
                "scan-panel",
                "viewfinder",
                "worker-src",
                "connect-src",
                "wasm-unsafe-eval",
                r#"name="box""#,
            ] {
                assert!(!page.contains(absent), "{absent}");
            }
            assert_eq!(page.contains(r#"id="result""#), entry.is_some());
            if entry.is_some() {
                assert!(page.contains(r#"<span class="number">H0-017</span>"#));
            }
        }
    }
}

#[test]
fn the_phone_form_keeps_the_camera_optional_and_manual_entries_local() {
    for language in Language::ALL {
        let mode = super::Mode::Static(super::Sheets::Phone);
        let page = super::lookup(language, None, mode).unwrap();
        assert!(page.contains(&format!(r#"pattern="H0-017|{KEYBOARD}""#)));
        assert!(page.contains(r#"id="viewfinder""#));
        assert!(page.contains(r#"type="module" src="scan.js""#));
        assert!(page.contains("form-action 'self'"));
        assert!(page.contains("worker-src 'self';"));
        assert!(!page.contains("blob:"));
        assert!(page.contains(r#"id="scan-panel" hidden"#));
        assert!(!page.contains(r#"name="box""#));
        assert!(!page.contains("https:"));
        let confirmed = super::lookup(language, Some("H0-017"), mode).unwrap();
        assert!(confirmed.contains(r#"<span class="number">H0-017</span>"#));
        assert!(!confirmed.contains("<script"));
        assert!(!confirmed.contains("wasm-unsafe-eval"));
        assert!(!confirmed.contains("connect-src"));
        assert!(!confirmed.contains("worker-src"));
        assert!(confirmed.contains("default-src 'none'"));
        assert!(!confirmed.contains(r#"name="box""#));
    }
}

#[test]
fn the_form_keeps_the_number_out_of_the_url() {
    for language in Language::ALL {
        let page = render(language, None).unwrap();
        assert!(page.contains(r#"<form method="post""#));
        assert!(page.contains(r#"for="box""#));
        assert!(page.contains(r#"type="text""#));
        assert!(page.contains(r#"aria-describedby="hint""#));
        assert!(!page.contains("aria-invalid"));
        for absent in ["<script", "https:", KEYBOARD, "H0-017"] {
            assert!(!page.contains(absent));
        }
    }
}

#[test]
fn a_keyboard_scan_and_short_number_show_the_same_review_without_a_movement() {
    for language in Language::ALL {
        let manual = render(language, Some("H0-017")).unwrap();
        assert_eq!(manual, render(language, Some(KEYBOARD)).unwrap());
        assert!(manual.contains(r#"<span class="number">H0-017</span>"#));
        assert!(manual.contains(r#"role="status""#));
        assert_eq!(manual.matches("<form ").count(), 1);
        assert!(!manual.contains(KEYBOARD));
    }
}

#[test]
fn a_miss_preserves_the_edit_and_links_the_correction() {
    for language in Language::ALL {
        for entry in ["H0-018", "4270361589204617385", "042703615892046173850"] {
            let page = render(language, Some(entry)).unwrap();
            assert!(page.contains(&format!("value=\"{entry}\"")));
            assert!(page.contains(r#"aria-invalid="true" aria-describedby="hint result""#));
            assert!(!page.contains("H0-017"));
        }
        let markup = render(language, Some(r#""><script>"#)).unwrap();
        assert!(markup.contains("&quot;&gt;&lt;script&gt;"));
        assert!(!markup.contains("<script>"));
    }
}

#[test]
fn the_scan_button_stays_hidden_until_the_trial_adapter_is_ready() {
    for language in Language::ALL {
        let html = render(language, None).unwrap();
        let (_, panel) = html.split_once("</form>").unwrap();
        assert!(panel.contains(r#"<div id="scan-panel" hidden>"#));
        assert!(panel.contains(r#"<button type="button" id="scan""#));
        assert!(panel.contains(r#"role="status" aria-atomic="true""#));
        for key in [
            "start",
            "stop",
            "active",
            "refused",
            "manual",
            "cancelled",
            "found",
        ] {
            let prefix = format!(r#"data-{key}=""#);
            let (_, rest) = panel.split_once(&prefix).unwrap();
            assert!(!rest.starts_with('"'));
        }
        assert!(
            !render(language, Some(KEYBOARD))
                .unwrap()
                .contains("scan-panel")
        );
    }
}

#[test]
fn stdin_never_truncates_to_a_valid_code() {
    assert_eq!(read_entry(KEYBOARD.as_bytes()).unwrap(), KEYBOARD);
    assert!(read_entry([b'A'; 64].as_slice()).is_ok());
    assert!(read_entry([b'A'; 65].as_slice()).is_err());
    assert!(read_entry(b"H0-017\n".as_slice()).is_err());
    assert!(read_entry([0xff].as_slice()).is_err());
}
