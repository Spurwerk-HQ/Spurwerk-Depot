// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Shared page heading, language navigation and colour scheme.

use std::fmt::Write;

use super::GalleryResult;
use super::catalogue::{Catalogue, Language, Message};

pub(super) fn inspector(
    language: Language,
    catalogue: &Catalogue,
    title: Message,
    sample: Message,
    destination: impl Fn(Language) -> String,
) -> GalleryResult<String> {
    let mut html = start(language, catalogue, title, destination)?;
    write!(
        html,
        r#"<header class="intro"><p class="eyebrow">{}</p>
<h1 id="result" tabindex="-1">{}</h1></header><div class="movement inspector">"#,
        catalogue.text(sample)?,
        catalogue.text(title)?
    )?;
    Ok(html)
}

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
<html lang="{}" dir="ltr" data-flieder-forced-colors="system-screen" data-flieder-page="a4">
<head>
<meta charset="utf-8">{extra}
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{}</title>
<link rel="stylesheet" href="theme.css">
</head>
<body class="flieder">
<a class="skip" href="#content">{}</a>
<header class="masthead">
<strong class="wordmark">{}</strong>
{navigation}"##,
        language.tag(),
        text(title)?,
        text(Message::SKIP_CONTENT)?,
        text(Message::BRAND)?,
    );
    appearance(&mut page, catalogue)?;
    page.push_str("</header>\n<main id=\"content\" tabindex=\"-1\">\n");
    Ok(page)
}

#[derive(Clone, Copy)]
enum Picker {
    Scheme,
    Density,
    Paper,
    Orientation,
}

fn appearance(page: &mut String, catalogue: &Catalogue) -> GalleryResult<()> {
    writeln!(
        page,
        r#"
<details class="display"><summary>{}</summary>"#,
        catalogue.text(Message::DISPLAY)?,
    )?;
    let dark = ("dark", Message::DARK);
    let light = ("light", Message::LIGHT);
    let contrast_dark = ("contrast-dark", Message::CONTRAST_DARK);
    let contrast_light = ("contrast-light", Message::CONTRAST_LIGHT);
    let modes = [
        ("system", Message::SYSTEM),
        dark,
        light,
        ("dimmed", Message::DIMMED),
        contrast_dark,
        contrast_light,
    ];
    let sizes = [
        ("automatic", Message::AUTOMATIC),
        ("compact", Message::COMPACT),
        ("comfortable", Message::COMFORTABLE),
        ("touch", Message::TOUCH),
    ];
    let print = [light, dark, contrast_light, contrast_dark];
    let orientations = [
        ("portrait", Message::PORTRAIT),
        ("landscape", Message::LANDSCAPE),
    ];
    page.push_str("<div>\n");
    choices(page, catalogue, Picker::Density, &sizes)?;
    writeln!(
        page,
        r#"<output id="effective-size" for="density">
<span class="using-compact">{}</span>
<span class="using-comfortable">{}</span>
<span class="using-touch">{}</span>
<span class="require-touch">{}</span>
</output></div>"#,
        catalogue.text(Message::USING_COMPACT)?,
        catalogue.text(Message::USING_COMFORTABLE)?,
        catalogue.text(Message::USING_TOUCH)?,
        catalogue.text(Message::TOUCH_ONLY)?,
    )?;
    page.push_str("<div class=\"settings\">\n");
    choices(page, catalogue, Picker::Scheme, &modes)?;
    choices(page, catalogue, Picker::Paper, &print)?;
    choices(page, catalogue, Picker::Orientation, &orientations)?;
    page.push_str("</div></details>\n");
    Ok(())
}

fn choices(
    page: &mut String,
    catalogue: &Catalogue,
    picker: Picker,
    options: &[(&str, Message)],
) -> GalleryResult<()> {
    let (name, legend) = match picker {
        Picker::Scheme => ("scheme", Message::SCHEME),
        Picker::Density => ("density", Message::DENSITY),
        Picker::Paper => ("paper", Message::PAPER),
        Picker::Orientation => ("orientation", Message::ORIENTATION),
    };
    writeln!(
        page,
        r#"<fieldset class="scheme" id="{name}">
<legend>{}</legend>"#,
        catalogue.text(legend)?,
    )?;
    let description = if let Picker::Density = picker {
        r#" aria-describedby="effective-size""#
    } else {
        ""
    };
    for (index, &(value, label)) in options.iter().enumerate() {
        let checked = if index == 0 { " checked" } else { "" };
        writeln!(
            page,
            concat!(
                r#"<label class="option"><input type="radio" name="{}" "#,
                r#"value="{}"{}{}>{}</label>"#
            ),
            name,
            value,
            checked,
            description,
            catalogue.text(label)?,
        )?;
    }
    page.push_str("</fieldset>\n");
    Ok(())
}

pub(super) fn error(
    page: &mut String,
    catalogue: &Catalogue,
    message: Message,
) -> GalleryResult<()> {
    write!(
        page,
        r#"<p class="feedback error" id="result" tabindex="-1" role="status">
{} {}</p>"#,
        include_str!("../assets/alert-circle.svg").trim_end(),
        catalogue.text(message)?,
    )?;
    Ok(())
}
