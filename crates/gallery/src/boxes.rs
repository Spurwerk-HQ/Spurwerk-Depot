// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Manual lookup and progressive enhancement for the printed trial box.

use std::fmt::Write;
use std::io::Read;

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

pub(super) fn render(language: Language, entry: Option<&str>) -> GalleryResult<String> {
    let catalogue = Catalogue::load(language)?;
    let text = |id| catalogue.text(id);
    let mut page = banner::start(language, &catalogue, Message::BOX_TITLE, |choice| {
        format!("{}-box.html", choice.tag())
    })?;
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
<form method="post" action="{}-box.html#result" autocomplete="off">
<label id="box-label" for="box">{}</label>
<div class="tools">
<input id="box" name="box" type="text" value="{field}" {feedback} required spellcheck="false">
<button type="submit">{}</button>
</div>
<p class="hint" id="hint">{}</p>
</form>"#,
        text(Message::BOX_AREA)?,
        text(Message::BOX_TITLE)?,
        text(Message::BOX_INTRO)?,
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
        scan_controls(&mut page, &catalogue)?;
    }
    page.push_str("</section>\n</main>\n</body>\n</html>\n");
    Ok(page)
}

fn scan_controls(page: &mut String, catalogue: &Catalogue) -> GalleryResult<()> {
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
</p>
</div>"#,
        text(Message::SCAN_STOP)?,
        text(Message::SCAN_ACTIVE)?,
        text(Message::SCAN_REFUSED)?,
        text(Message::SCAN_MANUAL)?,
        text(Message::SCAN_CANCELLED)?,
        text(Message::BOX_FOUND)?,
    )?;
    Ok(())
}
