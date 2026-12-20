// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Sortable vehicle results for local, script-free inspection.

use std::cmp::Ordering;
use std::fmt::Write;

use spwk_depot_equipment::api::Measurement;

use crate::GalleryResult;
use crate::catalogue::{Catalogue, Language, Message};
use crate::page::{Column, Order, Page, Selection, Sort, WagonRoute};
use crate::sample::{self, Locomotive, Wagon};

struct Row {
    number: &'static str,
    destination: Page,
    length: Measurement,
}

impl Row {
    fn compare(&self, other: &Self, sort: Sort) -> Ordering {
        let Sort(column, order) = sort;
        let number = self.number.cmp(other.number);
        let comparison = match column {
            Column::Number => number,
            Column::Length => match (self.length, other.length) {
                (Measurement::Known { length: a, .. }, Measurement::Known { length: b, .. }) => {
                    a.as_micrometres().cmp(&b.as_micrometres())
                }
                (Measurement::Known { .. }, _) => return Ordering::Less,
                (_, Measurement::Known { .. }) => return Ordering::Greater,
                _ => return number,
            },
        };
        match order {
            Order::Ascending => comparison,
            Order::Descending => comparison.reverse(),
        }
        .then(number)
    }
}

fn rows(language: Language, sort: Sort) -> GalleryResult<Vec<Row>> {
    let article = sample::locomotive()?;
    let mut rows = Vec::with_capacity(Locomotive::ALL.len() + Wagon::ALL.len());
    for loco in Locomotive::ALL {
        rows.push(Row {
            number: loco.number(),
            destination: Page::Vehicle {
                language,
                selection: Selection::All(loco),
            },
            length: loco.equipment()?.over_couplings(&article),
        });
    }
    for wagon in Wagon::ALL {
        rows.push(Row {
            number: wagon.number(),
            destination: Page::Wagon(WagonRoute { language, wagon }),
            length: wagon.record()?.dimensions().over_couplings,
        });
    }
    rows.sort_unstable_by(|a, b| a.compare(b, sort));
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
            catalogue.measurement(row.length)?,
        )?;
    }
    html.push_str("</tbody></table>");
    Ok(())
}
