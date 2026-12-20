// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Sortable vehicle results for local, script-free inspection.

use std::fmt::Write;

use spwk_depot_equipment::api::{Length, Measurement};

use crate::GalleryResult;
use crate::catalogue::{Catalogue, Language, Message};
use crate::page::{Column, Order, Page, Selection, Sort};
use crate::sample::{self, Locomotive, WAGON_NUMBER};

struct Row {
    number: &'static str,
    destination: Page,
    length: Length,
}

impl Row {
    fn new(
        number: &'static str,
        destination: Page,
        measurement: Measurement,
    ) -> GalleryResult<Self> {
        let Measurement::Known { length, .. } = measurement else {
            return Err("results require a measured coupling length".into());
        };
        Ok(Self {
            number,
            destination,
            length,
        })
    }
}

fn rows(language: Language, sort: Sort) -> GalleryResult<Vec<Row>> {
    let article = sample::locomotive()?;
    let mut rows = Vec::with_capacity(Locomotive::ALL.len() + 1);
    for loco in Locomotive::ALL {
        let destination = Page::Vehicle {
            language,
            selection: Selection::All(loco),
        };
        rows.push(Row::new(
            loco.number(),
            destination,
            loco.equipment()?.over_couplings(&article),
        )?);
    }
    rows.push(Row::new(
        WAGON_NUMBER,
        Page::Wagon { language },
        sample::wagon()?.over_couplings,
    )?);
    let Sort(column, order) = sort;
    rows.sort_unstable_by(|a, b| {
        let comparison = match column {
            Column::Number => a.number.cmp(b.number),
            Column::Length => a.length.as_micrometres().cmp(&b.length.as_micrometres()),
        };
        match order {
            Order::Ascending => comparison,
            Order::Descending => comparison.reverse(),
        }
        .then_with(|| a.number.cmp(b.number))
    });
    Ok(rows)
}

fn heading(
    html: &mut String,
    catalogue: &Catalogue,
    language: Language,
    sort: Sort,
    column: Column,
) -> GalleryResult<()> {
    let Sort(active, order) = sort;
    let (state, arrow, next) = if active == column {
        match order {
            Order::Ascending => (r#" aria-sort="ascending""#, "↑", Order::Descending),
            Order::Descending => (r#" aria-sort="descending""#, "↓", Order::Ascending),
        }
    } else {
        ("", "↕", Order::Ascending)
    };
    let (label, action) = match (column, next) {
        (Column::Number, Order::Ascending) => (Message::RESULT_NUMBER, Message::RESULT_LOWEST),
        (Column::Number, Order::Descending) => (Message::RESULT_NUMBER, Message::RESULT_HIGHEST),
        (Column::Length, Order::Ascending) => (Message::RESULT_LENGTH, Message::RESULT_SHORTEST),
        (Column::Length, Order::Descending) => (Message::RESULT_LENGTH, Message::RESULT_LONGEST),
    };
    let id = column.slug();
    writeln!(
        html,
        r#"<th scope="col"{state}><form class="tools" method="get" action="{}#sort-{id}">
<button type="submit" id="sort-{id}" aria-label="{}">{} <span aria-hidden="true">{arrow}</span></button>
</form></th>"#,
        Sort(column, next).name(language),
        catalogue.text(action)?,
        catalogue.text(label)?,
    )?;
    Ok(())
}

pub(super) fn table(
    html: &mut String,
    catalogue: &Catalogue,
    language: Language,
    sort: Sort,
) -> GalleryResult<()> {
    let text = |id| catalogue.text(id);
    write!(
        html,
        r#"<header class="intro"><h1>{}</h1><p>{}</p></header>
<table class="results"><caption>{}</caption><thead><tr>
<th scope="col" id="pick">{}</th>"#,
        text(Message::RESULTS)?,
        text(Message::RESULT_NOTE)?,
        text(Message::RESULT_CAPTION)?,
        text(Message::RESULT_PICK)?,
    )?;
    for column in [Column::Number, Column::Length] {
        heading(html, catalogue, language, sort, column)?;
    }
    html.push_str("</tr></thead><tbody>");
    for row in rows(language, sort)? {
        let number = row.number;
        writeln!(
            html,
            r#"<tr><td><label><input type="checkbox" id="pick-{number}" aria-labelledby="pick row-{number}"></label></td>
<th scope="row"><a class="number" id="row-{number}" href="{}#measured">{number}</a></th>
<td>{}</td></tr>"#,
            row.destination.name(),
            catalogue.with_length(Message::MILLIMETRES, row.length)?,
        )?;
    }
    html.push_str("</tbody></table>");
    Ok(())
}
