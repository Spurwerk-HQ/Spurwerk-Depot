// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Shared page heading, language navigation and colour scheme.

use std::fmt::Write;

use super::GalleryResult;
use super::catalogue::{Catalogue, Language, Message};

pub(super) fn start(
    language: Language,
    catalogue: &Catalogue,
    title: Message,
    destination: impl Fn(Language) -> String,
) -> GalleryResult<String> {
    with_head(language, catalogue, title, destination, "")
}

pub(super) fn with_head(
    language: Language,
    catalogue: &Catalogue,
    title: Message,
    destination: impl Fn(Language) -> String,
    extra: &'static str,
) -> GalleryResult<String> {
    let text = |id| catalogue.text(id);
    let mut page = format!(r#"<nav aria-label="{}">"#, text(Message::LANGUAGES)?);
    for choice in Language::ALL {
        let current = if choice == language {
            r#" aria-current="page""#
        } else {
            ""
        };
        let tag = choice.tag();
        let href = destination(choice);
        write!(
            page,
            r#"<a lang="{tag}" hreflang="{tag}" href="{href}"{current}>{}</a>"#,
            text(choice.name())?
        )?;
    }
    page.push_str("</nav>");
    frame(language, catalogue, title, extra, &page)
}

pub(super) fn frame(
    language: Language,
    catalogue: &Catalogue,
    title: Message,
    extra: &'static str,
    navigation: &str,
) -> GalleryResult<String> {
    let text = |id| catalogue.text(id);
    let mut page = format!(
        r##"<!doctype html>
<html lang="{}" dir="ltr">
<head>
<meta charset="utf-8">{extra}
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{}</title>
<link rel="stylesheet" href="theme.css">
</head>
<body>
<a class="skip" href="#content">{}</a>
<header class="masthead">
<strong class="wordmark">{}</strong>
{navigation}"##,
        language.tag(),
        text(title)?,
        text(Message::SKIP_CONTENT)?,
        text(Message::BRAND)?,
    );
    write!(
        page,
        r#"
<fieldset class="scheme">
<legend>{}</legend>
"#,
        text(Message::SCHEME)?,
    )?;
    let choices = [
        ("dark", Message::DARK),
        ("light", Message::LIGHT),
        ("system", Message::SYSTEM),
        ("dimmed", Message::DIMMED),
        ("contrast-dark", Message::CONTRAST_DARK),
        ("contrast-light", Message::CONTRAST_LIGHT),
    ];
    for (index, (value, label)) in choices.into_iter().enumerate() {
        let checked = if index == 0 { " checked" } else { "" };
        writeln!(
            page,
            r#"<label><input type="radio" name="scheme" value="{value}"{checked}>{}</label>"#,
            text(label)?,
        )?;
    }
    page.push_str("</fieldset>\n</header>\n<main id=\"content\" tabindex=\"-1\">\n");
    Ok(page)
}

pub(super) fn error(
    page: &mut String,
    catalogue: &Catalogue,
    message: Message,
) -> GalleryResult<()> {
    write!(
        page,
        r#"<p class="feedback error" id="result" tabindex="-1" role="status">
<svg aria-hidden="true" viewBox="0 0 20 20" fill="none" stroke="currentColor">
<circle cx="10" cy="10" r="8"/><path d="M10 5v6m0 2v2"/></svg> {}</p>"#,
        catalogue.text(message)?,
    )?;
    Ok(())
}
