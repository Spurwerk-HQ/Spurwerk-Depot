// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Semantic HTML for the gallery's measured and calculated values.

use std::fmt::Write;

use spwk_depot_equipment::api::{
    Bend, Length, Measurement, Pantograph, Position, Track, VehicleDimensions, VehicleEquipment,
};

use super::GalleryResult;
use super::catalogue::{Catalogue, Language, Message};
use super::inventory;
use super::page::Page;
use super::sample::{self, ALLOWANCES, DEFAULT_ALLOWANCE};

pub(super) fn render(route: Page) -> GalleryResult<String> {
    let language = route.language;
    let selected = route.selection.selected().ok_or("missing sample vehicle")?;
    let equipment = selected.equipment()?;
    let catalogue = Catalogue::load(language)?;
    let vehicle = sample::locomotive()?;
    let text = |id| catalogue.text(id);
    let mut page = format!(
        r#"<!doctype html>
<html lang="{}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{}</title>
<link rel="stylesheet" href="theme.css">
</head>
<body>
<header class="masthead">
<strong class="wordmark">{}</strong>
<nav aria-label="{}">"#,
        language.tag(),
        text(Message::TITLE)?,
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
        let href = Page {
            language: choice,
            ..route
        }
        .name();
        write!(
            page,
            r#"<a lang="{tag}" hreflang="{tag}" href="{href}"{current}>{}</a>"#,
            text(choice.name())?
        )?;
    }
    write!(
        page,
        r#"</nav>
</header>
<main>
<header class="intro">
<p class="eyebrow">{}</p>
<h1>{}</h1>
<p>{}</p>
</header>
<div class="inspector">
<div class="side">"#,
        text(Message::EYEBROW)?,
        text(Message::TITLE)?,
        text(Message::INTRO)?,
    )?;
    inventory::list(&mut page, &catalogue, route)?;
    write!(
        page,
        r#"<section aria-labelledby="measured">
<h2 id="measured" tabindex="-1">{} <span class="number">{}</span></h2>"#,
        text(Message::MEASUREMENTS)?,
        selected.number()
    )?;
    dimensions(&mut page, &catalogue, &vehicle, equipment)?;
    allowance_form(&mut page, &catalogue)?;
    write!(
        page,
        r#"</section></div>
<section aria-labelledby="openings">
<h2 id="openings">{}</h2>"#,
        text(Message::OPENINGS)?
    )?;
    heights(&mut page, &catalogue, &vehicle)?;
    widths(&mut page, &catalogue)?;
    writeln!(
        page,
        r#"<p class="note">{}</p>
</section>
</div>
</main>
<footer><small>{}</small></footer>
</body>
</html>"#,
        text(Message::NOTE)?,
        text(Message::FOOTER)?,
    )?;
    Ok(page)
}

fn whole_mm(length: Length) -> GalleryResult<u32> {
    length
        .whole_millimetres()
        .ok_or_else(|| "the sample requires whole millimetres".into())
}

fn measurement(catalogue: &Catalogue, data: Measurement) -> GalleryResult<String> {
    let Measurement::Known { length, .. } = data else {
        return Err("missing measurement for sample locomotive".into());
    };
    catalogue.with_value(Message::MILLIMETRES, whole_mm(length)?)
}

fn dimensions(
    page: &mut String,
    catalogue: &Catalogue,
    vehicle: &VehicleDimensions,
    equipment: VehicleEquipment,
) -> GalleryResult<()> {
    let Pantograph::Fitted {
        contact_wire_height,
        ..
    } = vehicle.pantograph
    else {
        return Err("the sample requires a pantograph".into());
    };
    page.push_str(r#"<dl class="metrics">"#);
    for (label, data) in [
        (Message::BUFFERS, vehicle.over_buffers),
        (Message::COUPLINGS, equipment.over_couplings(vehicle)),
        (Message::WIDTH, vehicle.maximum_width),
        (Message::WIRE, contact_wire_height),
    ] {
        writeln!(
            page,
            "<div><dt>{}</dt><dd>{}</dd></div>",
            catalogue.text(label)?,
            measurement(catalogue, data)?
        )?;
    }
    let source = if equipment.coupling_override.is_some() {
        Message::INDIVIDUAL
    } else {
        Message::INHERITED
    };
    write!(
        page,
        "<div class=\"source\"><dt>{}</dt><dd>{}</dd></div></dl>",
        catalogue.text(Message::COUPLING_SOURCE)?,
        catalogue.text(source)?,
    )?;
    Ok(())
}

fn allowance_form(page: &mut String, catalogue: &Catalogue) -> GalleryResult<()> {
    write!(
        page,
        r#"<form><fieldset aria-describedby="hint"><legend>{}</legend>"#,
        catalogue.text(Message::MARGIN)?
    )?;
    for value in ALLOWANCES {
        let checked = if value == DEFAULT_ALLOWANCE {
            " checked"
        } else {
            ""
        };
        writeln!(
            page,
            r#"<label><input type="radio" name="margin" value="{value}"{checked}>{}</label>"#,
            catalogue.with_value(Message::MILLIMETRES, value)?
        )?;
    }
    write!(
        page,
        r#"</fieldset><p class="hint" id="hint">{}</p></form>"#,
        catalogue.text(Message::HINT)?
    )?;
    Ok(())
}

fn heights(
    page: &mut String,
    catalogue: &Catalogue,
    vehicle: &VehicleDimensions,
) -> GalleryResult<()> {
    write!(
        page,
        r#"<table class="heights"><caption>{}</caption><thead><tr>
<th scope="col">{}</th><th scope="col">{}</th>"#,
        catalogue.text(Message::HEIGHTS)?,
        catalogue.text(Message::POSITION)?,
        catalogue.text(Message::MEASURED)?
    )?;
    for value in ALLOWANCES {
        write!(
            page,
            r#"<th scope="col" class="margin-{value}">{}</th>"#,
            catalogue.with_value(Message::REQUIRED, value)?
        )?;
    }
    page.push_str("</tr></thead><tbody>");
    for (label, position) in [
        (Message::LOWERED, Position::Lowered),
        (Message::WORKING, Position::Working),
        (Message::EXTENDED, Position::FullyExtended),
    ] {
        write!(
            page,
            r#"<tr><th scope="row">{}</th><td>{}</td>"#,
            catalogue.text(label)?,
            measurement(catalogue, vehicle.height(position))?
        )?;
        for value in ALLOWANCES {
            let required = vehicle.required_height(position, sample::margin(value)?)?;
            write!(
                page,
                r#"<td class="margin-{value}">{}</td>"#,
                catalogue.with_value(Message::MILLIMETRES, whole_mm(required)?)?
            )?;
        }
        page.push_str("</tr>");
    }
    page.push_str("</tbody></table>");
    Ok(())
}

fn widths(page: &mut String, catalogue: &Catalogue) -> GalleryResult<()> {
    write!(
        page,
        "<table><caption>{}</caption><thead><tr>",
        catalogue.text(Message::WIDTHS)?
    )?;
    for label in [
        Message::TRACK,
        Message::LEFT,
        Message::RIGHT,
        Message::TOTAL,
    ] {
        write!(page, r#"<th scope="col">{}</th>"#, catalogue.text(label)?)?;
    }
    page.push_str("</tr></thead><tbody>");
    for profile in sample::profiles()? {
        let name = match profile.track {
            Track::Straight => catalogue.text(Message::STRAIGHT)?,
            Track::Curve { direction, radius } => match direction {
                Bend::Left => catalogue.with_value(Message::CURVE, whole_mm(radius)?)?,
                Bend::Right => return Err("the sample uses a left curve".into()),
            },
            _ => return Err("unsupported sample track".into()),
        };
        write!(page, r#"<tr><th scope="row">{name}</th>"#)?;
        for length in [
            profile.left,
            profile.right,
            profile.width_for(profile.track)?,
        ] {
            write!(
                page,
                "<td>{}</td>",
                catalogue.with_value(Message::MILLIMETRES, whole_mm(length)?)?
            )?;
        }
        page.push_str("</tr>");
    }
    page.push_str("</tbody></table>");
    Ok(())
}
