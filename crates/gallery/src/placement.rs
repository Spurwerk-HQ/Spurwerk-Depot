// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Local placement rehearsal for a single wagon and one compartment.

use std::fmt::Write;

use spwk_depot_equipment::api::{Compartment, Margin, Measurement, StorageFit};
use spwk_depot_label_check::api::NUMBER as BOX_NUMBER;

use crate::GalleryResult;
use crate::banner;
use crate::catalogue::{Catalogue, Language, Message};
use crate::page::{MovementReview, Page, PositionTrial, WagonRoute};
use crate::sample;

pub(super) const SLOT: &str = "04";
const SHORT_MM: u32 = 120;
const AVAILABLE_MM: u32 = 130;

fn start(
    route: WagonRoute,
    catalogue: &Catalogue,
    title: Message,
    anchor: &str,
    destination: impl Fn(Language) -> String,
) -> GalleryResult<String> {
    let number = route.wagon.number();
    let mut html = banner::start(route.language, catalogue, title, destination)?;
    write!(
        html,
        r#"<header class="intro"><h1 id="{anchor}" tabindex="-1">{}</h1><p>{}</p></header>
<div class="movement"><div role="region" aria-labelledby="{anchor}"><dl class="metrics">"#,
        catalogue.text(title)?,
        catalogue.text(Message::MOVE_SAMPLE)?
    )?;
    write!(
        html,
        "<div><dt>{}</dt><dd>{number}</dd></div>
<div><dt>{}</dt><dd>{BOX_NUMBER}</dd></div>
<div><dt>{}</dt><dd>{SLOT}</dd></div>",
        catalogue.text(Message::MOVE_WAGON)?,
        catalogue.text(Message::MOVE_BOX)?,
        catalogue.text(Message::PLACE_SLOT)?,
    )?;
    Ok(html)
}

pub(super) fn locate(route: WagonRoute) -> GalleryResult<String> {
    let catalogue = Catalogue::load(route.language)?;
    let mut html = banner::start(route.language, &catalogue, Message::BOX_TITLE, |choice| {
        Page::Locate(route.localised(choice)).name()
    })?;
    writeln!(
        html,
        r#"<header class="intro">
<p class="eyebrow">{} <span class="number">{}</span></p>
<h1>{}</h1>
</header>
<div class="lookup" role="region" aria-labelledby="box-label">
<form method="get" action="{}#check" autocomplete="off">"#,
        catalogue.text(Message::MOVE_WAGON)?,
        route.wagon.number(),
        catalogue.text(Message::BOX_TITLE)?,
        PositionTrial::Vacant.name(route),
    )?;
    crate::boxes::compartment_field(&mut html, &catalogue, SLOT)?;
    writeln!(
        html,
        r#"
<p class="hint" id="hint">{}</p>
</form>
<nav aria-labelledby="cancel"><a id="cancel" href="{}#place">{}</a></nav>
</div></main></body></html>"#,
        catalogue.with_text(Message::LOCATE_HINT, BOX_NUMBER)?,
        Page::Wagon(route).name(),
        catalogue.text(Message::PLACE_CANCEL)?,
    )?;
    Ok(html)
}

pub(super) struct Assessment {
    pub(super) fit: StorageFit,
    wagon: Measurement,
    usable: Measurement,
}

impl Assessment {
    pub(super) fn new(trial: PositionTrial, wagon: Measurement) -> GalleryResult<Self> {
        let (space, usable) = match trial {
            PositionTrial::Vacant => (Compartment::Vacant, sample::measured(AVAILABLE_MM)?),
            PositionTrial::Short => (Compartment::Vacant, sample::measured(SHORT_MM)?),
            PositionTrial::Unknown => (Compartment::Vacant, Measurement::Unknown),
            PositionTrial::Occupied => (Compartment::Occupied, sample::measured(AVAILABLE_MM)?),
        };
        let fit = space.assess(usable, wagon, Margin::None);
        Ok(Self { fit, wagon, usable })
    }

    pub(super) fn describe(&self, html: &mut String, catalogue: &Catalogue) -> GalleryResult<()> {
        let Self { fit, wagon, usable } = *self;
        for (id, value) in [(Message::COUPLINGS, wagon), (Message::PLACE_USABLE, usable)] {
            write!(
                html,
                "<div><dt>{}</dt><dd>{}</dd></div>",
                catalogue.text(id)?,
                catalogue.measurement(value)?
            )?;
        }
        html.push_str("</dl>");
        let status = match fit {
            StorageFit::Occupied => Message::PLACE_OCCUPIED,
            StorageFit::Unknown if !matches!(wagon, Measurement::Known { .. }) => {
                Message::PLACE_UNMEASURED
            }
            StorageFit::Unknown => Message::PLACE_UNKNOWN,
            StorageFit::Fits => Message::PLACE_FITS,
            StorageFit::Overlength { .. } => Message::PLACE_SHORT,
            StorageFit::Overflow => return Err("unrepresentable trial length".into()),
            _ => return Err("unsupported placement decision".into()),
        };
        writeln!(
            html,
            r#"<p id="decision" class="feedback">{}</p>"#,
            catalogue.text(status)?
        )?;
        Ok(())
    }
}

pub(super) fn review(route: WagonRoute, trial: PositionTrial) -> GalleryResult<String> {
    let wagon = route.wagon.record()?.dimensions().over_couplings;
    let assessment = Assessment::new(trial, wagon)?;
    let catalogue = Catalogue::load(route.language)?;
    let mut html = start(route, &catalogue, Message::PLACE_TITLE, "check", |choice| {
        trial.name(route.localised(choice))
    })?;
    assessment.describe(&mut html, &catalogue)?;
    decision(&mut html, route, &catalogue, assessment.fit)?;
    html.push_str("</div>");
    cases(&mut html, route, &catalogue, trial)?;
    html.push_str("</div></main></body></html>\n");
    Ok(html)
}

fn decision(
    html: &mut String,
    route: WagonRoute,
    catalogue: &Catalogue,
    fit: StorageFit,
) -> GalleryResult<()> {
    write!(
        html,
        r#"<a href="{}#place">{}</a>"#,
        Page::Wagon(route).name(),
        catalogue.text(Message::PLACE_CANCEL)?
    )?;
    if fit == StorageFit::Occupied {
        return Ok(());
    }
    write!(
        html,
        r#"<form class="tools" method="get" action="{}#placed" autocomplete="off">"#,
        Page::Placed(route).name()
    )?;
    if matches!(fit, StorageFit::Overlength { .. }) {
        write!(
            html,
            "<label class=\"option\"><input type=\"checkbox\" required \
             aria-describedby=\"decision\">{}</label>",
            catalogue.text(Message::PLACE_ACCEPT)?
        )?;
    }
    write!(
        html,
        r#"<button type="submit" class="primary" aria-describedby="decision">{}</button></form>"#,
        catalogue.text(Message::PLACE_CONFIRM)?
    )?;
    Ok(())
}

fn cases(
    html: &mut String,
    route: WagonRoute,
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
            PositionTrial::Vacant => catalogue.text(Message::PLACE_FREE_CASE)?,
            PositionTrial::Short => catalogue.with_value(Message::PLACE_SHORTER_CASE, SHORT_MM)?,
            PositionTrial::Unknown => catalogue.text(Message::PLACE_UNKNOWN_CASE)?,
            PositionTrial::Occupied => catalogue.text(Message::PLACE_OCCUPIED_CASE)?,
        };
        write!(html, r#"<a href="{}#check">{label}</a>"#, trial.name(route))?;
    }
    html.push_str("</nav></section>");
    Ok(())
}

pub(super) fn placed(route: WagonRoute) -> GalleryResult<String> {
    let catalogue = Catalogue::load(route.language)?;
    let mut html = start(route, &catalogue, Message::PLACE_DONE, "placed", |choice| {
        Page::Placed(route.localised(choice)).name()
    })?;
    writeln!(
        html,
        r#"</dl><nav class="choices" aria-labelledby="placed">
<a href="{}#place">{}</a>
<a href="{}#comparison">{}</a>
</nav></div></div></main></body></html>"#,
        Page::Wagon(route).name(),
        catalogue.text(Message::PLACE_UNDO)?,
        MovementReview::Pending.name(route),
        catalogue.text(Message::PLACE_CONFLICT)?
    )?;
    Ok(html)
}
