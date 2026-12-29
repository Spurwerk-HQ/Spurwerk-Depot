// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Single-choice inspection and drive filtering for the example article.

use std::fmt::Write;

use spwk_depot_equipment::api::PantographDrive;

use crate::GalleryResult;
use crate::catalogue::{Catalogue, Language, Message};
use crate::page::Selection;

pub(super) fn list(
    html: &mut String,
    catalogue: &Catalogue,
    language: Language,
    current_selection: Selection,
) -> GalleryResult<()> {
    let selected = current_selection
        .selected()
        .ok_or("missing selected locomotive")?;
    let (selection, action) = match current_selection {
        Selection::All(_) => (Selection::Fitted, Message::FILTER_DRIVE),
        Selection::Fitted => (Selection::All(selected), Message::CLEAR_FILTER),
    };
    let count = u32::try_from(current_selection.results().count())?;
    write!(
        html,
        r#"<section class="vehicles" aria-labelledby="vehicles">
<div class="tools">
<h2 id="vehicles">{}</h2>
<form method="get" action="{}"><button type="submit" class="primary">{}</button></form>
</div>
<ul>"#,
        catalogue.with_value(Message::COUNT, count)?,
        selection.name(language),
        catalogue.text(action)?,
    )?;
    for item in current_selection.results() {
        let current = item == selected;
        let selection = if current {
            current_selection
        } else {
            Selection::All(item)
        };
        let target = selection.name(language);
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
