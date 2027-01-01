// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Search through the offline gallery's bounded form input.

use std::error::Error;
use std::io::{self, Write};
use std::process::{Command, Output, Stdio};

fn submit(locale: &str, data: &[u8]) -> io::Result<Output> {
    let mut trial = Command::new(env!("CARGO_BIN_EXE_spwk-depot-gallery"))
        .args(["--article-search", locale])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    trial
        .stdin
        .take()
        .ok_or_else(|| io::Error::other("missing input pipe"))?
        .write_all(data)?;
    trial.wait_with_output()
}

fn page(locale: &str, data: &[u8]) -> Result<String, Box<dyn Error>> {
    let output = submit(locale, data)?;
    assert!(output.status.success(), "{:?}", output.stderr);
    Ok(String::from_utf8(output.stdout)?.replace(['\u{2068}', '\u{2069}'], ""))
}

#[test]
fn same_packaging_requires_an_explicit_choice_in_the_selected_inventory()
-> Result<(), Box<dyn Error>> {
    for locale in ["de-DE", "en-GB"] {
        for identifier in ["00120340", "000-A"] {
            let input = format!("private\0{identifier}\0\0\0");
            let html = page(locale, input.as_bytes())?;
            assert!(html.contains(r##"href="#private-1""##));
            assert!(html.contains(r##"href="#private-3""##));
            assert!(!html.contains(r##"href="#private-2""##));
            assert!(!html.contains("club-1"));
            assert!(!html.contains("aria-current=\"true\""));
            assert!(html.contains(&format!("value=\"{identifier}\"")));
            assert!(!html.contains("<script"));
        }
    }
    Ok(())
}

#[test]
fn filters_intersect_without_disclosing_other_inventories() -> Result<(), Box<dyn Error>> {
    let both = page("de-DE", b"private\0Rhein\0set\0h0\0")?;
    assert!(both.contains(r##"href="#private-1""##));
    assert!(!both.contains("Rheingold B4"));
    assert!(!both.contains("Silberling"));
    assert!(both.contains("1 Treffer"));
    assert!(both.contains(r#"value="set" checked"#));
    assert!(both.contains(r#"value="h0" checked"#));

    let club = page("en-GB", b"club\0\0\0h0\0")?;
    assert!(club.contains(r##"href="#club-1""##));
    assert!(club.contains("1 result"));
    assert!(!club.contains("Rheingold"));
    let empty = page("en-GB", b"club\0\0set\0\0")?;
    assert!(empty.contains("0 results"));
    assert!(!empty.contains("Silberling"));
    assert!(empty.contains("Clear filters"));
    Ok(())
}

#[test]
fn literal_input_stays_in_the_field_and_invalid_frames_are_private() -> Result<(), Box<dyn Error>> {
    let html = page("de-DE", b"private\0\"><script>\0\0\0")?;
    assert!(!html.contains("<script>"));
    assert!(html.contains("&quot;&gt;&lt;script&gt;"));
    for input in [
        "other\0private-data\0\0\0",
        "private\0private-data\0h0\0set\0",
        "private\0private-data\0\0",
        "private\0private-data\0\0\0extra",
    ] {
        let output = submit("en-GB", input.as_bytes())?;
        assert!(!output.status.success());
        assert_eq!(output.stdout, b"");
        assert!(!String::from_utf8_lossy(&output.stderr).contains("private-data"));
    }
    Ok(())
}

#[test]
fn clearing_discards_the_query_and_tags_but_keeps_the_inventory() -> Result<(), Box<dyn Error>> {
    let html = page("en-GB", b"club\0Rhein\0clear\0\0")?;
    assert!(html.contains(r#"value="club" selected"#));
    assert!(html.contains(r#"name="query" value="""#));
    assert!(html.contains("Silberling AB"));
    assert!(!html.contains("Rheingold"));
    Ok(())
}

#[test]
fn returning_targets_the_opened_article_even_for_a_single_result() -> Result<(), Box<dyn Error>> {
    let html = page("en-GB", b"private\0B4\0set\0\0")?;
    assert!(html.contains(r##"id="result-private-3" href="#private-3""##));
    assert!(html.contains(r#"class="article-detail" id="private-3""#));
    assert!(html.contains(r##"href="#result-private-3""##));
    assert!(html.contains(r#"<span class="selection">Selected</span>"#));
    assert!(!html.contains("private-1"));
    assert!(html.contains(r#"class="field-frame""#));
    assert!(html.contains(r#"class="data" role="group" aria-labelledby="matches" tabindex="0""#));
    assert_eq!(
        html.matches("<nav").count(),
        html.matches("<nav aria-").count()
    );
    Ok(())
}

#[test]
fn identifiers_are_exact_and_query_limits_count_bytes() -> Result<(), Box<dyn Error>> {
    for partial in ["0012034", "00-A"] {
        let input = format!("private\0{partial}\0\0\0");
        assert!(page("en-GB", input.as_bytes())?.contains("0 results"));
    }
    let limit = "ü".repeat(128);
    let valid = format!("private\0{limit}\0\0\0");
    assert!(page("de-DE", valid.as_bytes())?.contains(&limit));
    let excess = format!("private\0{limit}x\0\0\0");
    let output = submit("de-DE", excess.as_bytes())?;
    assert!(!output.status.success());
    assert_eq!(output.stdout, b"");
    Ok(())
}
