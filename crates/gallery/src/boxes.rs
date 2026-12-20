// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Manual lookup and progressive enhancement for the printed trial box.

use std::fmt::Write;
use std::io::Read;
use std::path::Path;

use spwk_depot_label_check::api::{self, Decision, Visibility};

use super::GalleryResult;
use super::banner;
use super::catalogue::{Catalogue, Language, Message, escape_html};

#[cfg(test)]
mod tests;

const ENTRY_LIMIT: u64 = 64;

pub(super) fn read_entry(input: impl Read) -> GalleryResult<String> {
    let mut entry = String::new();
    let mut bounded = input.take(ENTRY_LIMIT + 1);
    bounded.read_to_string(&mut entry)?;
    if bounded.limit() == 0 || entry.chars().any(char::is_control) {
        return Err("expected one bounded box identifier".into());
    }
    Ok(entry)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Server,
    Phone,
}

pub(super) fn export_phone(directory: &Path) -> GalleryResult<()> {
    std::fs::create_dir(directory)?;
    for language in Language::ALL {
        let tag = language.tag();
        for (page, entry) in [("box", None), ("review", Some(api::NUMBER))] {
            std::fs::write(
                directory.join(format!("{tag}-{page}.html")),
                phone(language, entry)?,
            )?;
        }
    }
    std::fs::write(directory.join("theme.css"), include_str!("theme.css"))?;
    Ok(())
}

pub(super) fn render(language: Language, entry: Option<&str>) -> GalleryResult<String> {
    lookup(language, entry, Mode::Server)
}

fn phone(language: Language, entry: Option<&str>) -> GalleryResult<String> {
    lookup(language, entry, Mode::Phone)
}

const REVIEW_POLICY: &str = r#"
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'self'; base-uri 'none'; form-action 'self'">
<meta name="referrer" content="no-referrer">"#;

const PHONE_POLICY: &str = r#"
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; worker-src 'self'; style-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'self'">
<meta name="referrer" content="no-referrer">"#;

fn lookup(language: Language, entry: Option<&str>, mode: Mode) -> GalleryResult<String> {
    let catalogue = Catalogue::load(language)?;
    let text = |id| catalogue.text(id);
    let (head, method, target, attributes, intro) = match mode {
        Mode::Server => (
            "",
            "post",
            "box",
            String::from(r#"name="box""#),
            Message::BOX_INTRO,
        ),
        Mode::Phone => (
            if entry.is_some() {
                REVIEW_POLICY
            } else {
                PHONE_POLICY
            },
            "get",
            "review",
            format!(r#"pattern="{}|{}""#, api::NUMBER, api::IDENTIFIER),
            Message::PHONE_INTRO,
        ),
    };
    let mut page = banner::with_head(
        language,
        &catalogue,
        Message::BOX_TITLE,
        |choice| format!("{}-box.html", choice.tag()),
        head,
    )?;
    let found = entry.and_then(|value| {
        if let Decision::Review(number) = api::submit(value.as_bytes(), || Visibility::Permitted) {
            Some(number)
        } else {
            None
        }
    });
    let field = escape_html(found.or(entry).unwrap_or_default());
    let invalid = entry.is_some() && found.is_none();
    let feedback = if invalid {
        r#"aria-invalid="true" aria-describedby="hint result""#
    } else {
        r#"aria-describedby="hint""#
    };
    write!(
        page,
        r#"<header class="intro">
<p class="eyebrow">{}</p>
<h1>{}</h1>
<p>{}</p>
</header>
<section class="lookup" aria-labelledby="box-label">
<form method="{method}" action="{}-{target}.html#result" autocomplete="off">
<label id="box-label" for="box">{}</label>
<div class="tools">
<input id="box" {attributes} type="text" value="{field}" {feedback} required spellcheck="false">
<button type="submit">{}</button>
</div>
<p class="hint" id="hint">{}</p>
</form>"#,
        text(Message::BOX_AREA)?,
        text(Message::BOX_TITLE)?,
        text(intro)?,
        language.tag(),
        text(Message::BOX_FIELD)?,
        text(Message::BOX_SUBMIT)?,
        text(Message::BOX_HINT)?,
    )?;
    if let Some(number) = found {
        write!(
            page,
            r#"<div class="feedback" id="result" tabindex="-1" role="status">
<h2>{} <span class="number">{}</span></h2>
<p>{}</p></div>"#,
            text(Message::BOX_FOUND)?,
            escape_html(number),
            text(Message::BOX_NOTE)?,
        )?;
    } else if invalid {
        write!(
            page,
            r#"<p class="feedback error" id="result" tabindex="-1" role="status">
<svg aria-hidden="true" viewBox="0 0 20 20" fill="none" stroke="currentColor">
<circle cx="10" cy="10" r="8"/><path d="M10 5v6m0 2v2"/></svg> {}</p>"#,
            text(Message::BOX_ERROR)?,
        )?;
    }
    if entry.is_none() {
        scan_controls(&mut page, &catalogue, mode)?;
    } else if mode == Mode::Phone {
        write!(
            page,
            r#"<a href="{}-box.html">{}</a>"#,
            language.tag(),
            text(Message::SCAN_START)?
        )?;
    }
    page.push_str("</section>\n</main>\n</body>\n</html>\n");
    Ok(page)
}

fn scan_controls(page: &mut String, catalogue: &Catalogue, mode: Mode) -> GalleryResult<()> {
    let text = |id| catalogue.text(id);
    let start = text(Message::SCAN_START)?;
    write!(
        page,
        r#"<div id="scan-panel" hidden>
<div class="tools">
<button type="button" id="scan" data-start="{start}" data-stop="{}"
 data-active="{}" data-refused="{}" data-manual="{}"
 data-cancelled="{}" data-found="{}">{start}</button>
</div>
<p role="status" aria-atomic="true">
<span id="scan-status"></span> <strong id="scan-box" class="number" hidden></strong>
</p>"#,
        text(Message::SCAN_STOP)?,
        text(Message::SCAN_ACTIVE)?,
        text(Message::SCAN_REFUSED)?,
        text(Message::SCAN_MANUAL)?,
        text(Message::SCAN_CANCELLED)?,
        text(Message::BOX_FOUND)?,
    )?;
    if mode == Mode::Phone {
        write!(
            page,
            r#"<p class="hint">{}</p>
<div id="viewfinder" aria-hidden="true"></div>
<script type="module" src="scan.js"></script>"#,
            text(Message::PHONE_SCAN)?
        )?;
    }
    page.push_str("\n</div>");
    Ok(())
}
