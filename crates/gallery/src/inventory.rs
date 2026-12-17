// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Single-choice inspection and drive filtering for the example article.

use std::fmt::Write;

use spwk_depot_equipment::api::PantographDrive;

use crate::GalleryResult;
use crate::catalogue::{Catalogue, Message};
use crate::page::{Page, Selection};

pub(super) fn list(html: &mut String, catalogue: &Catalogue, page: Page) -> GalleryResult<()> {
    let selected = page
        .selection
        .selected()
        .ok_or("missing selected locomotive")?;
    let (selection, action) = match page.selection {
        Selection::All(_) => (Selection::Fitted, Message::FILTER_DRIVE),
        Selection::Fitted => (Selection::All(selected), Message::CLEAR_FILTER),
    };
    let count = u32::try_from(page.selection.results().count())?;
    write!(
        html,
        r#"<section class="vehicles" aria-labelledby="vehicles">
<div class="tools">
<h2 id="vehicles">{}</h2>
<form method="get" action="{}"><button type="submit">{}</button></form>
</div>
<ul>"#,
        catalogue.with_value(Message::COUNT, count)?,
        Page { selection, ..page }.name(),
        catalogue.text(action)?,
    )?;
    for item in page.selection.results() {
        let current = item == selected;
        let selection = if current {
            page.selection
        } else {
            Selection::All(item)
        };
        let target = Page { selection, ..page }.name();
        let state = if current {
            r#" aria-current="true""#
        } else {
            ""
        };
        let drive = match item.drive() {
            PantographDrive::Fitted => Message::FITTED,
            PantographDrive::Prepared => Message::PREPARED,
            PantographDrive::Absent | PantographDrive::Unknown => {
                return Err("unavailable drive state in example".into());
            }
        };
        writeln!(
            html,
            r#"<li><a href="{target}#measured"{state}><strong>{}</strong>
<span>{}</span></a></li>"#,
            item.number(),
            catalogue.text(drive)?,
        )?;
    }
    html.push_str("</ul></section>");
    Ok(())
}
