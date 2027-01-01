// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Script-free article search and explicit selection in the gallery.

use std::fmt::Write;

use crate::GalleryResult;
use crate::banner;
use crate::catalogue::{Catalogue, Language, Message, escape_html};
use crate::finder::{Collection, Search, Tag, Variant};

pub(super) fn render(language: Language, search: &Search) -> GalleryResult<String> {
    let catalogue = Catalogue::load(language)?;
    let text = |id| catalogue.text(id);
    let mut nav = format!(r#"<nav aria-label="{}">"#, text(Message::LANGUAGES)?);
    for locale in Language::ALL {
        let tag = locale.tag();
        if locale == language {
            write!(
                nav,
                r#"<span aria-current="page">{}</span>"#,
                text(locale.name())?
            )?;
        } else {
            write!(
                nav,
                r#"<button type="submit" form="finder" lang="{tag}"
formaction="{tag}-articles.html">{}</button>"#,
                text(locale.name())?
            )?;
        }
    }
    nav.push_str("</nav>");
    let mut html = banner::frame(language, &catalogue, Message::FIND_TITLE, "", "")?;
    write!(
        html,
        r#"<header class="intro"><p class="eyebrow">{}</p><h1>{}</h1></header>"#,
        text(Message::FIND_SAMPLE)?,
        text(Message::FIND_TITLE)?
    )?;
    filters(&mut html, &catalogue, language, search)?;
    let rows = search.results();
    let count = catalogue.with_value(Message::FIND_COUNT, u32::try_from(rows.len())?)?;
    let inventory = search.collection.key();
    write!(
        html,
        r#"<div class="inspector"><section class="results" aria-labelledby="matches">
<h2 id="matches" tabindex="-1">{count}</h2>"#
    )?;
    if rows.is_empty() {
        write!(html, "<p>{}</p>", text(Message::FIND_EMPTY)?)?;
    } else {
        write!(
            html,
            r#"<div class="data" role="group" aria-labelledby="matches" tabindex="0">
<table><caption>{}</caption><thead><tr><th scope="col">{}</th>
<th scope="col">{}</th></tr></thead><tbody>"#,
            text(search.collection.name())?,
            text(Message::FIND_ITEM)?,
            text(Message::FIND_NUMBER)?
        )?;
        for item in &rows {
            let id = item.id.0;
            write!(
                html,
                r##"<tr><th scope="row">
<a id="result-{inventory}-{id}" href="#{inventory}-{id}">{} <span class="selection">{}</span></a>
</th><td>{}</td></tr>"##,
                escape_html(item.name),
                text(Message::FIND_SELECTED)?,
                number(item.number, &catalogue)?
            )?;
        }
        html.push_str("</tbody></table></div>");
    }
    html.push_str("</section>");
    for item in rows {
        details(&mut html, &catalogue, inventory, item)?;
    }
    html.push_str("</div>");
    html.push_str(&nav);
    html.push_str("</main></body></html>\n");
    Ok(html)
}

fn filters(
    html: &mut String,
    catalogue: &Catalogue,
    language: Language,
    search: &Search,
) -> GalleryResult<()> {
    let text = |id| catalogue.text(id);
    write!(
        html,
        r#"<form role="search" class="finder" id="finder" method="post" action="{}-articles.html">
<label>{}<select name="inventory">"#,
        language.tag(),
        text(Message::FIND_INVENTORY)?
    )?;
    for group in Collection::ALL {
        let selected = if group == search.collection {
            " selected"
        } else {
            ""
        };
        write!(
            html,
            r#"<option value="{}"{selected}>{}</option>"#,
            group.key(),
            text(group.name())?
        )?;
    }
    write!(
        html,
        r#"</select></label>
<label>{}<span class="field-frame">
<input type="search" dir="auto" name="query" value="{}"></span></label>
<fieldset><legend>{}</legend>"#,
        text(Message::FIND_QUERY)?,
        escape_html(&search.query),
        text(Message::FIND_TAGS)?
    )?;
    for tag in Tag::ALL {
        let checked = if search.tags.contains(&tag) {
            " checked"
        } else {
            ""
        };
        write!(
            html,
            r#"<label class="option">
<input type="checkbox" name="tag" value="{}"{checked}>{}</label>"#,
            tag.key(),
            escape_html(tag.label())
        )?;
    }
    write!(
        html,
        r#"</fieldset><div class="tools"><button type="submit" class="primary">{}</button>
<button type="submit" name="clear" value="all">{}</button></div>
</form>"#,
        text(Message::FIND_SUBMIT)?,
        text(Message::FIND_CLEAR)?
    )?;
    Ok(())
}

fn number(value: Option<&str>, catalogue: &Catalogue) -> GalleryResult<String> {
    value.map_or_else(|| catalogue.text(Message::UNKNOWN), |v| Ok(escape_html(v)))
}

fn details(
    html: &mut String,
    catalogue: &Catalogue,
    inventory: &str,
    item: &Variant,
) -> GalleryResult<()> {
    let text = |id| catalogue.text(id);
    write!(
        html,
        r#"<section class="article-detail" id="{inventory}-{}" tabindex="-1"
aria-labelledby="title-{}">
<h2 id="title-{}">{}</h2>
<dl class="metrics"><div><dt>{}</dt><dd>{}</dd></div>
<div><dt>{}</dt><dd>{}</dd></div></dl>"#,
        item.id.0,
        item.id.0,
        item.id.0,
        escape_html(item.name),
        text(Message::FIND_NUMBER)?,
        number(item.number, catalogue)?,
        text(Message::FIND_BARCODE)?,
        number(item.gtin, catalogue)?
    )?;
    for tag in item.tags {
        write!(
            html,
            r#"<span class="tag">{}</span>"#,
            escape_html(tag.label())
        )?;
    }
    write!(
        html,
        r##"<p class="actions"><a href="#result-{inventory}-{}">{}</a></p></section>"##,
        item.id.0,
        text(Message::FIND_BACK)?
    )?;
    Ok(())
}
