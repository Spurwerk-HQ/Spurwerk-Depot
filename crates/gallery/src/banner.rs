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
    let mut page = format!(
        r#"<!doctype html>
<html lang="{}">
<head>
<meta charset="utf-8">{extra}
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{}</title>
<link rel="stylesheet" href="theme.css">
</head>
<body>
<header class="masthead">
<strong class="wordmark">{}</strong>
<nav aria-label="{}">"#,
        language.tag(),
        text(title)?,
        text(Message::BRAND)?,
        text(Message::LANGUAGES)?,
    );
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
    write!(
        page,
        r#"</nav>
<fieldset class="scheme">
<legend>{}</legend>
<label><input type="radio" name="scheme" value="dark" checked>{}</label>
<label><input type="radio" name="scheme" value="light">{}</label>
<label><input type="radio" name="scheme" value="system">{}</label>
</fieldset>
</header>
<main>
"#,
        text(Message::SCHEME)?,
        text(Message::DARK)?,
        text(Message::LIGHT)?,
        text(Message::SYSTEM)?,
    )?;
    Ok(page)
}
