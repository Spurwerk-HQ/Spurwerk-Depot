// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Static comparison, confirmation and outcomes for an offline wagon move.

use std::fmt::Write;

use spwk_depot_label_check::api::NUMBER as BOX_NUMBER;

use crate::GalleryResult;
use crate::banner;
use crate::catalogue::{Catalogue, Message};
use crate::page::{Destination, MovementReview, WagonRoute};

pub(super) fn render(route: WagonRoute, review: MovementReview) -> GalleryResult<String> {
    let catalogue = Catalogue::load(route.language)?;
    let number = route.wagon.number();
    let title = title(review);
    let mut html = banner::start(route.language, &catalogue, title, |choice| {
        review.name(route.localised(choice))
    })?;
    write!(
        html,
        r#"<header class="intro">
<p class="eyebrow">{} <span class="number">{number}</span></p>
<h1>{}</h1>
<p>{}</p>
</header>
<div class="movement">"#,
        catalogue.text(Message::MOVE_WAGON)?,
        catalogue.text(title)?,
        catalogue.text(Message::MOVE_SAMPLE)?,
    )?;
    match review {
        MovementReview::Pending => {
            comparison(&mut html, &catalogue)?;
            choices(&mut html, &catalogue, route)?;
        }
        MovementReview::Confirm(choice) => {
            comparison(&mut html, &catalogue)?;
            confirmation(&mut html, &catalogue, route, choice)?;
        }
        MovementReview::Result(choice) => outcome(&mut html, &catalogue, route, choice)?,
    }
    html.push_str("</div>\n</main>\n</body>\n</html>\n");
    Ok(html)
}

pub(super) fn comparison(html: &mut String, catalogue: &Catalogue) -> GalleryResult<()> {
    let text = |id| catalogue.text(id);
    write!(
        html,
        r#"<section aria-labelledby="comparison">
<h2 id="comparison" tabindex="-1">{}</h2>
<dl class="comparison">
<div><dt>{}</dt><dd>{} <span class="number">{BOX_NUMBER}</span></dd></div>
<div><dt>{}</dt><dd>{}</dd></div>
<div><dt>{}</dt><dd>{}</dd></div>
</dl>
</section>"#,
        text(Message::MOVE_LOCATION)?,
        text(Message::MOVE_BASE)?,
        text(Message::MOVE_BOX)?,
        text(Message::MOVE_LOCAL)?,
        text(Message::MOVE_LAYOUT)?,
        text(Message::MOVE_CURRENT)?,
        text(Message::MOVE_WORKSHOP)?,
    )?;
    Ok(())
}

fn choices(html: &mut String, catalogue: &Catalogue, route: WagonRoute) -> GalleryResult<()> {
    write!(
        html,
        r#"<section aria-labelledby="question">
<h2 id="question">{}</h2>
<p>{}</p>
<nav class="choices" aria-labelledby="question">"#,
        catalogue.text(Message::MOVE_QUESTION)?,
        catalogue.text(Message::MOVE_CONFLICT)?,
    )?;
    for choice in Destination::ALL {
        let label = label(choice);
        writeln!(
            html,
            r#"<a id="{}" href="{}#review">{}</a>"#,
            choice.slug(),
            MovementReview::Confirm(choice).name(route),
            catalogue.text(label)?,
        )?;
    }
    html.push_str("</nav>\n</section>");
    Ok(())
}

fn confirmation(
    html: &mut String,
    catalogue: &Catalogue,
    route: WagonRoute,
    choice: Destination,
) -> GalleryResult<()> {
    let (question, effect, confirm) = confirmation_text(choice);
    write!(
        html,
        r#"<section aria-labelledby="review">
<h2 id="review" tabindex="-1">{}</h2>
<p id="effect">{}</p>
<form class="tools" method="get" action="{}#result" aria-labelledby="review">
<a href="{}#{}">{}</a>
<button type="submit" class="primary" aria-describedby="effect">{}</button>
</form>
</section>"#,
        catalogue.text(question)?,
        catalogue.text(effect)?,
        MovementReview::Result(choice).name(route),
        MovementReview::Pending.name(route),
        choice.slug(),
        catalogue.text(Message::MOVE_CANCEL)?,
        catalogue.text(confirm)?,
    )?;
    Ok(())
}

fn outcome(
    html: &mut String,
    catalogue: &Catalogue,
    route: WagonRoute,
    choice: Destination,
) -> GalleryResult<()> {
    let (location, effect) = outcome_text(choice);
    write!(
        html,
        r#"<section aria-labelledby="result">
<h2 id="result" tabindex="-1">{}</h2>
<div role="status">
<strong>{}</strong>
<p>{}</p>
</div>
<a href="{}#comparison">{}</a>
</section>"#,
        catalogue.text(Message::MOVE_OUTCOME)?,
        catalogue.text(location)?,
        catalogue.text(effect)?,
        MovementReview::Pending.name(route),
        catalogue.text(Message::MOVE_RESET)?,
    )?;
    Ok(())
}

pub(super) const fn title(review: MovementReview) -> Message {
    match review {
        MovementReview::Pending => Message::MOVE_PENDING,
        MovementReview::Confirm(_) => Message::MOVE_REVIEW,
        MovementReview::Result(_) => Message::MOVE_RESULT,
    }
}

pub(super) const fn label(choice: Destination) -> Message {
    match choice {
        Destination::Layout => Message::MOVE_REVIEW_LAYOUT,
        Destination::Workshop => Message::MOVE_REVIEW_WORKSHOP,
    }
}

pub(super) const fn confirmation_text(choice: Destination) -> (Message, Message, Message) {
    match choice {
        Destination::Layout => (
            Message::MOVE_TO_LAYOUT,
            Message::MOVE_LAYOUT_EFFECT,
            Message::MOVE_CONFIRM_LAYOUT,
        ),
        Destination::Workshop => (
            Message::MOVE_KEEP_WORKSHOP,
            Message::MOVE_WORKSHOP_EFFECT,
            Message::MOVE_CONFIRM_WORKSHOP,
        ),
    }
}

pub(super) const fn outcome_text(choice: Destination) -> (Message, Message) {
    match choice {
        Destination::Layout => (Message::MOVE_LAYOUT, Message::MOVE_MOVED),
        Destination::Workshop => (Message::MOVE_WORKSHOP, Message::MOVE_KEPT),
    }
}
