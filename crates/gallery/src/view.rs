// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Semantic HTML for the gallery's measured and calculated values.

use std::fmt::Write;

use spwk_depot_equipment::api::{
    Bend, Measurement, Pantograph, Position, Track, VehicleDimensions, VehicleEquipment,
    WagonCategory,
};

use super::GalleryResult;
use super::catalogue::{self, Catalogue, Language, Message};
use super::inventory;
use super::movement;
use super::page::{Page, Selection, Sort, WagonRoute};
use super::sample::{self, ALLOWANCES, DEFAULT_ALLOWANCE, Locomotive, Wagon};

pub(super) fn category_label(category: WagonCategory) -> GalleryResult<Message> {
    match category {
        WagonCategory::Coach => Ok(Message::COACH),
        WagonCategory::Freight => Ok(Message::FREIGHT),
        _ => Err("unsupported sample category".into()),
    }
}

pub(super) fn render(route: Page) -> GalleryResult<String> {
    match route {
        Page::Vehicle {
            language,
            selection,
        } => vehicle(language, selection),
        Page::Wagon(route) => wagon(route),
        Page::Results { language, sort } => {
            let catalogue = Catalogue::load(language)?;
            let mut page =
                super::banner::start(language, &catalogue, Message::RESULTS, |choice| {
                    sort.name(choice)
                })?;
            super::results::table(&mut page, &catalogue, language, sort)?;
            finish(page, &catalogue)
        }
        Page::Placement { route, trial } => super::placement::review(route, trial),
        Page::Locate(route) => super::placement::locate(route),
        Page::Placed(route) => super::placement::placed(route),
        Page::Movement { route, review } => movement::render(route, review),
    }
}

fn vehicle(language: Language, selection: Selection) -> GalleryResult<String> {
    let selected = selection.selected().ok_or("missing sample vehicle")?;
    let equipment = selected.equipment()?;
    let catalogue = Catalogue::load(language)?;
    let vehicle = sample::locomotive()?;
    let text = |id| catalogue.text(id);
    let mut page = super::banner::start(language, &catalogue, Message::TITLE, |language| {
        selection.name(language)
    })?;
    write!(
        page,
        r#"<header class="intro">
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
    inventory::list(&mut page, &catalogue, language, selection)?;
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
<h2 id="openings">{}</h2>
<div class="data" role="group" aria-labelledby="openings" tabindex="0">"#,
        text(Message::OPENINGS)?
    )?;
    heights(&mut page, &catalogue, &vehicle)?;
    widths(&mut page, &catalogue)?;
    writeln!(
        page,
        r#"</div><p class="note">{}</p></section></div>"#,
        text(Message::CURVE_LIMIT)?,
    )?;
    if selection == Selection::All(Locomotive::Standard) {
        writeln!(
            page,
            r#"<nav aria-label="{}"><a id="wagon" href="{}#measured">{}</a>
<a href="{}">{}</a></nav>"#,
            text(Message::EXAMPLES)?,
            Page::Wagon(WagonRoute {
                language,
                wagon: Wagon::First
            })
            .name(),
            text(Message::WAGON_TITLE)?,
            Sort::DEFAULT.name(language),
            text(Message::RESULTS)?,
        )?;
    }
    finish(page, &catalogue)
}

fn wagon(route: WagonRoute) -> GalleryResult<String> {
    let language = route.language;
    let catalogue = Catalogue::load(language)?;
    let text = |id| catalogue.text(id);
    let record = route.wagon.record()?;
    let vehicle = record.dimensions();
    let number = route.wagon.number();
    let category = category_label(record.article.category())?;
    let note = match route.wagon {
        Wagon::First => Message::WAGON_NOTE,
        Wagon::Second => Message::UNMEASURED_NOTE,
    };
    let mut page = super::banner::start(language, &catalogue, Message::WAGON_TITLE, |choice| {
        Page::Wagon(route.localised(choice)).name()
    })?;
    write!(
        page,
        r#"<header class="intro"><h1>{}</h1></header>
<section aria-labelledby="measured">
<h2 id="measured" tabindex="-1">{} <span class="number">{number}</span></h2>
<dl class="metrics">
<div><dt>{}</dt><dd>{}</dd></div>
<div><dt>{}</dt><dd>{}</dd></div>"#,
        text(Message::WAGON_TITLE)?,
        text(Message::MEASUREMENTS)?,
        text(Message::DESIGNATION)?,
        catalogue::escape_html(record.article.designation()),
        text(Message::CATEGORY)?,
        text(category)?,
    )?;
    for (label, data) in [
        (Message::BUFFERS, vehicle.over_buffers),
        (Message::COUPLINGS, vehicle.over_couplings),
        (Message::WIDTH, vehicle.maximum_width),
        (Message::WAGON_RUNNING, vehicle.height(Position::Lowered)),
        (Message::WAGON_WORKING, vehicle.height(Position::Working)),
        (
            Message::WAGON_EXTENDED,
            vehicle.height(Position::FullyExtended),
        ),
    ] {
        metric(&mut page, &catalogue, label, data)?;
    }
    writeln!(
        page,
        r#"</dl><p class="note">{}</p></section>
<nav aria-label="{}"><a href="{}#wagon">{}</a>
<a href="{}#row-{number}">{}</a>
<a id="place" href="{}#box">{}</a></nav>"#,
        text(note)?,
        text(Message::EXAMPLES)?,
        Selection::All(Locomotive::Standard).name(language),
        text(Message::LOCOMOTIVES)?,
        Sort::DEFAULT.name(language),
        text(Message::RESULTS)?,
        Page::Locate(route).name(),
        text(Message::BOX_TITLE)?,
    )?;
    finish(page, &catalogue)
}

fn finish(mut page: String, catalogue: &Catalogue) -> GalleryResult<String> {
    writeln!(
        page,
        "</main>\n<footer><small>{}</small></footer>\n</body>\n</html>",
        catalogue.text(Message::FOOTER)?,
    )?;
    Ok(page)
}

fn metric(
    page: &mut String,
    catalogue: &Catalogue,
    label: Message,
    data: Measurement,
) -> GalleryResult<()> {
    let class = match data {
        Measurement::Known { .. } => "",
        Measurement::Unknown | Measurement::Inapplicable => r#" class="source""#,
    };
    writeln!(
        page,
        "<div{class}><dt>{}</dt><dd>{}</dd></div>",
        catalogue.text(label)?,
        catalogue.measurement(data)?
    )?;
    Ok(())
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
        metric(page, catalogue, label, data)?;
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
            "<label class=\"option\"><input type=\"radio\" \
             name=\"margin\" value=\"{value}\"{checked}>{}</label>",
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
            catalogue.measurement(vehicle.height(position))?
        )?;
        for value in ALLOWANCES {
            let required = vehicle.required_height(position, sample::margin(value)?)?;
            write!(
                page,
                r#"<td class="margin-{value}">{}</td>"#,
                catalogue.with_length(Message::MILLIMETRES, required)?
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
    let profiles = sample::profiles()?;
    for track in [
        Track::Straight,
        sample::curve(Bend::Left)?,
        sample::curve(Bend::Right)?,
    ] {
        let name = match track {
            Track::Straight => catalogue.text(Message::STRAIGHT)?,
            Track::Curve { direction, radius } => match direction {
                Bend::Left => catalogue.with_length(Message::CURVE, radius)?,
                Bend::Right => catalogue.with_length(Message::RIGHT_CURVE, radius)?,
            },
            _ => return Err("unsupported sample track".into()),
        };
        write!(page, r#"<tr><th scope="row">{name}</th>"#)?;
        if let Some(profile) = profiles.iter().find(|profile| profile.track == track) {
            for length in [profile.left, profile.right, profile.width_for(track)?] {
                write!(
                    page,
                    "<td>{}</td>",
                    catalogue.with_length(Message::MILLIMETRES, length)?
                )?;
            }
        } else {
            write!(
                page,
                r#"<td colspan="3">{}</td>"#,
                catalogue.text(Message::UNKNOWN)?
            )?;
        }
        page.push_str("</tr>");
    }
    page.push_str("</tbody></table>");
    Ok(())
}

#[cfg(test)]
mod tests {
    use spwk_depot_equipment::api::{Length, Measurement, Source};

    use super::{Catalogue, Language};

    #[test]
    fn exact_display_preserves_submillimetre_digits_and_localises_the_decimal_mark() {
        let english = Catalogue::load(Language::English).unwrap();
        let german = Catalogue::load(Language::German).unwrap();
        for (micrometres, expected) in [
            (1, "0.001"),
            (19_050, "19.05"),
            (25_400, "25.4"),
            (208_000, "208"),
            (208_005, "208.005"),
            (208_125, "208.125"),
            (4_294_967_295, "4294967.295"),
            (999_999_999_999, "999999999.999"),
        ] {
            let value = Measurement::Known {
                length: Length::from_micrometres(micrometres).unwrap(),
                source: Source::Measured,
            };
            for (catalogue, number) in [
                (&english, expected.to_owned()),
                (&german, expected.replace('.', ",")),
            ] {
                let shown = catalogue.measurement(value).unwrap();
                assert_eq!(
                    shown.replace(['\u{2068}', '\u{2069}'], ""),
                    format!("{number} mm")
                );
            }
        }
    }
}
