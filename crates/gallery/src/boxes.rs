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
    Ok(crate::fields::single(input, ENTRY_LIMIT)?)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Server,
    Static(Sheets),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Sheets {
    Keyboard,
    Phone,
}

pub(super) fn export(directory: &Path, sheets: Sheets) -> GalleryResult<()> {
    std::fs::create_dir(directory)?;
    for language in Language::ALL {
        let tag = language.tag();
        for (page, entry) in [("box", None), ("review", Some(api::NUMBER))] {
            std::fs::write(
                directory.join(format!("{tag}-{page}.html")),
                lookup(language, entry, Mode::Static(sheets))?,
            )?;
        }
    }
    super::assets::export(directory)?;
    Ok(())
}

pub(super) fn render(language: Language, entry: Option<&str>) -> GalleryResult<String> {
    lookup(language, entry, Mode::Server)
}

const REVIEW_POLICY: &str = concat!(
    "\n",
    r#"<meta http-equiv="Content-Security-Policy" content="default-src 'none'; "#,
    r#"style-src 'self'; font-src 'self'; "#,
    r#"base-uri 'none'; form-action 'self'">"#,
    "\n",
    r#"<meta name="referrer" content="no-referrer">"#,
);

const PHONE_POLICY: &str = concat!(
    "\n",
    r#"<meta http-equiv="Content-Security-Policy" content="default-src 'none'; "#,
    r#"script-src 'self' 'wasm-unsafe-eval'; "#,
    r#"worker-src 'self'; style-src 'self'; font-src 'self'; "#,
    r#"connect-src 'self'; base-uri 'none'; form-action 'self'">"#,
    "\n",
    r#"<meta name="referrer" content="no-referrer">"#,
);

#[derive(Clone, Copy)]
enum Entry<'a> {
    Empty,
    Review(&'a str),
    Invalid(&'a str),
}

impl<'a> Entry<'a> {
    fn check(input: Option<&'a str>) -> Self {
        let Some(value) = input else {
            return Self::Empty;
        };
        if let Decision::Review(number) = api::submit(value.as_bytes(), || Visibility::Permitted) {
            Self::Review(number)
        } else {
            Self::Invalid(value)
        }
    }
}

pub(super) fn compartment_field(
    page: &mut String,
    catalogue: &Catalogue,
    slot: &str,
) -> GalleryResult<()> {
    field(
        page,
        catalogue,
        Input::Trial,
        Entry::Empty,
        &catalogue.with_text(Message::CHECK_SLOT, slot)?,
    )
}

#[derive(Clone, Copy)]
enum Input {
    Wagon,
    Post,
    Trial,
}

fn field(
    page: &mut String,
    catalogue: &Catalogue,
    input: Input,
    entry: Entry<'_>,
    submit: &str,
) -> GalleryResult<()> {
    let action = match input {
        Input::Wagon => r#" name="action" value="find""#,
        Input::Post | Input::Trial => "",
    };
    let attributes = match input {
        Input::Post | Input::Wagon => String::from(r#"name="box""#),
        Input::Trial => format!(r#"pattern="{}|{}""#, api::NUMBER, api::IDENTIFIER),
    };
    let value = match entry {
        Entry::Empty => String::new(),
        Entry::Review(number) | Entry::Invalid(number) => escape_html(number),
    };
    let focus = if matches!((input, entry), (Input::Wagon, Entry::Invalid(_))) {
        " autofocus"
    } else {
        ""
    };
    let feedback = match entry {
        Entry::Invalid(_) => r#"aria-invalid="true" aria-describedby="hint result""#,
        Entry::Empty | Entry::Review(_) => r#"aria-describedby="hint""#,
    };
    write!(
        page,
        "<label id=\"box-label\" for=\"box\">{}</label>\n\
         <div class=\"tools\">\n\
         <span class=\"field-frame\"><input id=\"box\" {attributes} \
         type=\"text\" value=\"{value}\" \
         {feedback}{focus} required spellcheck=\"false\"></span>\n\
         <button type=\"submit\"{action} class=\"primary\">{submit}</button>\n\
         </div>",
        catalogue.text(Message::BOX_FIELD)?,
    )?;
    Ok(())
}

pub(super) fn wagon_field(
    page: &mut String,
    catalogue: &Catalogue,
    value: &str,
    problem: Option<Message>,
) -> GalleryResult<()> {
    let entry = if problem.is_some() {
        Entry::Invalid(value)
    } else {
        Entry::Review(value)
    };
    field(
        page,
        catalogue,
        Input::Wagon,
        entry,
        &catalogue.with_text(Message::CHECK_SLOT, crate::placement::SLOT)?,
    )
}

fn lookup(language: Language, entry: Option<&str>, mode: Mode) -> GalleryResult<String> {
    let catalogue = Catalogue::load(language)?;
    let text = |id| catalogue.text(id);
    let (head, method, target, input, intro) = match mode {
        Mode::Server => ("", "post", "box", Input::Post, Message::BOX_INTRO),
        Mode::Static(sheets) => {
            let policy = match (sheets, entry) {
                (Sheets::Phone, None) => PHONE_POLICY,
                (Sheets::Phone, Some(_)) | (Sheets::Keyboard, _) => REVIEW_POLICY,
            };
            let intro = match sheets {
                Sheets::Phone => Message::PHONE_INTRO,
                Sheets::Keyboard => Message::BOX_INTRO,
            };
            (policy, "get", "review", Input::Trial, intro)
        }
    };
    let mut page = banner::with_head(
        language,
        &catalogue,
        Message::BOX_TITLE,
        |choice| format!("{}-box.html", choice.tag()),
        head,
    )?;
    let entry = Entry::check(entry);
    write!(
        page,
        r#"<header class="intro">
<p class="eyebrow">{}</p>
<h1>{}</h1>
<p>{}</p>
</header>
<div class="lookup" role="region" aria-labelledby="box-label">
<form method="{method}" action="{}-{target}.html#result" autocomplete="off">
"#,
        text(Message::BOX_AREA)?,
        text(Message::BOX_TITLE)?,
        text(intro)?,
        language.tag(),
    )?;
    field(
        &mut page,
        &catalogue,
        input,
        entry,
        &text(Message::BOX_SUBMIT)?,
    )?;
    write!(
        page,
        r#"
<p class="hint" id="hint">{}</p>
</form>"#,
        text(Message::BOX_HINT)?,
    )?;
    if let Entry::Review(number) = entry {
        write!(
            page,
            r#"<div class="feedback" id="result" tabindex="-1" role="status">
<h2>{} <span class="number">{}</span></h2>
<p>{}</p></div>"#,
            text(Message::BOX_FOUND)?,
            escape_html(number),
            text(Message::BOX_NOTE)?,
        )?;
    } else if matches!(entry, Entry::Invalid(_)) {
        banner::error(&mut page, &catalogue, Message::BOX_ERROR)?;
    }
    match (mode, entry) {
        (Mode::Server | Mode::Static(Sheets::Phone), Entry::Empty) => {
            scan_controls(&mut page, &catalogue, mode)?;
        }
        (Mode::Static(sheets), Entry::Review(_) | Entry::Invalid(_)) => {
            let link = match sheets {
                Sheets::Keyboard => Message::BOX_TITLE,
                Sheets::Phone => Message::SCAN_START,
            };
            write!(
                page,
                r#"<a href="{}-box.html">{}</a>"#,
                language.tag(),
                text(link)?
            )?;
        }
        (Mode::Static(Sheets::Keyboard), Entry::Empty)
        | (Mode::Server, Entry::Review(_) | Entry::Invalid(_)) => {}
    }
    page.push_str("</div>\n</main>\n</body>\n</html>\n");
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
    if mode == Mode::Static(Sheets::Phone) {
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
