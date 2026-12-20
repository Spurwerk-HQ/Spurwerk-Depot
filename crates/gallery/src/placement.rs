// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Local placement rehearsal for a single wagon and one compartment.

use std::fmt::Write;

use spwk_depot_equipment::api::{Compartment, Margin, Measurement, StorageFit};
use spwk_depot_label_check::api::NUMBER as BOX_NUMBER;

use crate::GalleryResult;
use crate::banner;
use crate::catalogue::{Catalogue, Language, Message};
use crate::page::{MovementReview, Page, PositionTrial};
use crate::sample::{self, WAGON_NUMBER};

const SLOT: &str = "04";
const SHORT_MM: u32 = 120;
const AVAILABLE_MM: u32 = 130;

fn start(
    language: Language,
    catalogue: &Catalogue,
    title: Message,
    anchor: &str,
    destination: impl Fn(Language) -> String,
) -> GalleryResult<String> {
    let mut html = banner::start(language, catalogue, title, destination)?;
    write!(
        html,
        r#"<header class="intro"><h1 id="{anchor}" tabindex="-1">{}</h1><p>{}</p></header>
<div class="movement"><section aria-labelledby="{anchor}"><dl class="metrics">"#,
        catalogue.text(title)?,
        catalogue.text(Message::MOVE_SAMPLE)?
    )?;
    write!(
        html,
        "<div><dt>{}</dt><dd>{WAGON_NUMBER}</dd></div>
<div><dt>{}</dt><dd>{BOX_NUMBER}</dd></div>
<div><dt>{}</dt><dd>{SLOT}</dd></div>",
        catalogue.text(Message::MOVE_WAGON)?,
        catalogue.text(Message::MOVE_BOX)?,
        catalogue.text(Message::PLACE_SLOT)?,
    )?;
    Ok(html)
}

pub(super) fn review(language: Language, trial: PositionTrial) -> GalleryResult<String> {
    let (space, usable) = match trial {
        PositionTrial::Vacant => (Compartment::Vacant, sample::measured(AVAILABLE_MM)?),
        PositionTrial::Short => (Compartment::Vacant, sample::measured(SHORT_MM)?),
        PositionTrial::Unknown => (Compartment::Vacant, Measurement::Unknown),
        PositionTrial::Occupied => (Compartment::Occupied, sample::measured(AVAILABLE_MM)?),
    };
    let wagon = sample::wagon()?.over_couplings;
    let fit = space.assess(usable, wagon, Margin::None);
    let catalogue = Catalogue::load(language)?;
    let text = |id| catalogue.text(id);
    let mut html = start(
        language,
        &catalogue,
        Message::PLACE_TITLE,
        "check",
        |choice| trial.name(choice),
    )?;
    for (id, value) in [(Message::COUPLINGS, wagon), (Message::PLACE_USABLE, usable)] {
        write!(
            html,
            "<div><dt>{}</dt><dd>{}</dd></div>",
            text(id)?,
            catalogue.measurement(value)?
        )?;
    }
    html.push_str("</dl>");
    decision(&mut html, language, &catalogue, fit)?;
    html.push_str("</section>");
    cases(&mut html, language, &catalogue, trial)?;
    html.push_str("</div></main></body></html>\n");
    Ok(html)
}

fn decision(
    html: &mut String,
    language: Language,
    catalogue: &Catalogue,
    fit: StorageFit,
) -> GalleryResult<()> {
    let status = match fit {
        StorageFit::Occupied => Message::PLACE_OCCUPIED,
        StorageFit::Unknown => Message::PLACE_UNKNOWN,
        StorageFit::Fits => Message::PLACE_FITS,
        StorageFit::Overlength { .. } => Message::PLACE_SHORT,
        StorageFit::Overflow => return Err("unrepresentable trial length".into()),
        _ => return Err("unsupported placement decision".into()),
    };
    write!(
        html,
        r#"<p id="decision" class="feedback">{}</p>
<a href="{}#place">{}</a>"#,
        catalogue.text(status)?,
        Page::Wagon { language }.name(),
        catalogue.text(Message::PLACE_CANCEL)?
    )?;
    if fit == StorageFit::Occupied {
        return Ok(());
    }
    write!(
        html,
        r#"<form class="tools" method="get" action="{}#placed" autocomplete="off">"#,
        Page::Placed { language }.name()
    )?;
    if matches!(fit, StorageFit::Overlength { .. }) {
        write!(
            html,
            r#"<label><input type="checkbox" required aria-describedby="decision">{}</label>"#,
            catalogue.text(Message::PLACE_ACCEPT)?
        )?;
    }
    write!(
        html,
        r#"<button type="submit" aria-describedby="decision">{}</button></form>"#,
        catalogue.text(Message::PLACE_CONFIRM)?
    )?;
    Ok(())
}

fn cases(
    html: &mut String,
    language: Language,
    catalogue: &Catalogue,
    current: PositionTrial,
) -> GalleryResult<()> {
    write!(
        html,
        r#"<section><h2 id="cases">{}</h2><nav aria-labelledby="cases" class="choices">"#,
        catalogue.text(Message::PLACE_CASES)?
    )?;
    for trial in PositionTrial::ALL {
        if trial == current {
            continue;
        }
        let label = match trial {
            PositionTrial::Vacant => Message::PLACE_FREE_CASE,
            PositionTrial::Short => Message::PLACE_SHORT_CASE,
            PositionTrial::Unknown => Message::PLACE_UNKNOWN_CASE,
            PositionTrial::Occupied => Message::PLACE_OCCUPIED_CASE,
        };
        write!(
            html,
            r#"<a href="{}#check">{}</a>"#,
            trial.name(language),
            catalogue.text(label)?
        )?;
    }
    html.push_str("</nav></section>");
    Ok(())
}

pub(super) fn placed(language: Language) -> GalleryResult<String> {
    let catalogue = Catalogue::load(language)?;
    let mut html = start(
        language,
        &catalogue,
        Message::PLACE_DONE,
        "placed",
        |language| Page::Placed { language }.name(),
    )?;
    writeln!(
        html,
        r#"</dl><nav class="choices" aria-labelledby="placed">
<a href="{}#place">{}</a>
<a href="{}#comparison">{}</a>
</nav></section></div></main></body></html>"#,
        Page::Wagon { language }.name(),
        catalogue.text(Message::PLACE_UNDO)?,
        MovementReview::Pending.name(language),
        catalogue.text(Message::PLACE_CONFLICT)?
    )?;
    Ok(html)
}
