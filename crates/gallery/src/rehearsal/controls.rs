// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Ordinary HTML controls for the in-memory rehearsal.

use std::fmt::Write;

use spwk_depot_equipment::api::{Measurement, StorageFit, WagonCategory};
use spwk_depot_label_check::api::NUMBER as BOX_NUMBER;

use super::{Feedback, Stage, Trial};
use crate::catalogue::{Catalogue, Language, Message, escape_html};
use crate::page::{Destination, MovementReview};
use crate::{GalleryResult, banner, boxes, length_form, movement, placement, view};

const NUMBER: &str = "H0-005";

impl Trial {
    pub(crate) fn html(&self) -> GalleryResult<String> {
        let c = Catalogue::load(self.language)?;
        let title = match self.stage() {
            Stage::Create => Message::TRIAL_TITLE,
            Stage::Measure => Message::LENGTH_TITLE,
            Stage::Locate => Message::BOX_TITLE,
            Stage::Review => Message::PLACE_TITLE,
            Stage::Placed => Message::PLACE_DONE,
            Stage::Conflict(review) => movement::title(review),
        };
        let focus = self.heading_focus();
        let mut html = banner::frame(self.language, &c, title, "", "")?;
        write!(
            html,
            "<header class=\"intro\">\
             <h1 id=\"stage\" tabindex=\"-1\"{focus}>{}</h1><p>{}</p></header>",
            c.text(title)?,
            c.text(Message::MOVE_SAMPLE)?
        )?;
        if self.stage() != Stage::Create {
            let category = self.category.ok_or("missing category")?;
            write!(
                html,
                "<p class=\"eyebrow\"><span class=\"number\">{NUMBER}</span> \
                 · <bdi>{}</bdi> · {}</p>",
                escape_html(&self.name),
                c.text(view::category_label(category)?)?
            )?;
        }
        write!(
            html,
            r#"<form method="post" action="wagon.html" autocomplete="off" class="movement">"#
        )?;
        match self.stage() {
            Stage::Create => self.create_fields(&mut html, &c)?,
            Stage::Measure => self.measure_fields(&mut html, &c)?,
            Stage::Locate => self.locate_fields(&mut html, &c)?,
            Stage::Review | Stage::Placed => self.position(&mut html, &c)?,
            Stage::Conflict(review) => conflict(&mut html, &c, review)?,
        }
        if let Feedback::Correction(error) = self.feedback {
            banner::error(&mut html, &c, error)?;
        }
        let other = match self.language {
            Language::English => Language::German,
            Language::German => Language::English,
        };
        write!(
            html,
            "<div class=\"tools\"><button type=\"submit\" lang=\"{}\" \
             name=\"action\" value=\"switch\" formnovalidate>{}\
             </button></div></form></main></body></html>",
            other.tag(),
            c.text(other.name())?
        )?;
        Ok(html)
    }

    const fn problem(&self) -> Option<Message> {
        match self.feedback {
            Feedback::Initial | Feedback::Accepted => None,
            Feedback::Correction(message) => Some(message),
        }
    }

    fn heading_focus(&self) -> &'static str {
        match (self.stage(), &self.feedback) {
            (Stage::Create, Feedback::Correction(_)) if !self.name.trim().is_empty() => {
                r#" autofocus aria-describedby="result""#
            }
            (_, Feedback::Initial | Feedback::Correction(_)) => "",
            (_, Feedback::Accepted) => " autofocus",
        }
    }

    fn create_fields(&self, html: &mut String, c: &Catalogue) -> GalleryResult<()> {
        let error = if self.problem().is_some() && self.name.trim().is_empty() {
            r#" aria-invalid="true" aria-describedby="result" autofocus"#
        } else {
            ""
        };
        write!(
            html,
            "<div class=\"lookup\"><label for=\"designation\">{}</label>\
             <div class=\"tools\"><span class=\"field-frame\">\
             <input type=\"text\" name=\"designation\" \
             id=\"designation\" dir=\"auto\" value=\"{}\"{error} required>\
             </span></div></div>\n\
             <fieldset><legend>{}</legend>",
            c.text(Message::TRIAL_NAME)?,
            escape_html(&self.name),
            c.text(Message::CATEGORY)?
        )?;
        for (slug, category) in [
            ("coach", WagonCategory::Coach),
            ("freight", WagonCategory::Freight),
        ] {
            let checked = if self.category == Some(category) {
                " checked"
            } else {
                ""
            };
            write!(
                html,
                "<label class=\"option\"><input type=\"radio\" \
                 name=\"category\" value=\"{slug}\"{checked} required>{}</label>",
                c.text(view::category_label(category)?)?
            )?;
        }
        html.push_str("</fieldset>");
        actions(html, c, [("create", Message::TRIAL_CREATE)])
    }

    fn measure_fields(&self, html: &mut String, c: &Catalogue) -> GalleryResult<()> {
        write!(
            html,
            r#"<div class="lookup"><p>{}</p>"#,
            c.text(Message::TRIAL_SKIP)?
        )?;
        length_form::controls(
            html,
            c,
            self.length(),
            self.problem().is_some(),
            length_form::Form::Wagon,
        )?;
        if self.problem().is_none()
            && let Ok(Measurement::Known { length, .. }) = self.measurement()
        {
            write!(
                html,
                r#"<p class="feedback" role="status">{}</p>"#,
                c.with_length(Message::LENGTH_RESULT, length)?
            )?;
        }
        html.push_str("</div>");
        actions(
            html,
            c,
            [
                ("edit", Message::TRIAL_EDIT),
                ("locate", Message::BOX_TITLE),
            ],
        )
    }

    fn locate_fields(&self, html: &mut String, c: &Catalogue) -> GalleryResult<()> {
        html.push_str(r#"<div class="lookup">"#);
        boxes::wagon_field(html, c, &self.box_code, self.problem())?;
        write!(
            html,
            r#"<p class="hint" id="hint">{}</p></div>"#,
            c.with_text(Message::LOCATE_HINT, BOX_NUMBER)?
        )?;
        actions(html, c, [("back", Message::LENGTH_TITLE)])
    }

    fn position(&self, html: &mut String, c: &Catalogue) -> GalleryResult<()> {
        write!(
            html,
            "<dl class=\"metrics\"><div><dt>{}</dt><dd>{BOX_NUMBER}</dd></div>\
             <div><dt>{}</dt><dd>{}</dd></div>",
            c.text(Message::MOVE_BOX)?,
            c.text(Message::PLACE_SLOT)?,
            placement::SLOT
        )?;
        if self.stage() == Stage::Placed {
            html.push_str("</dl>");
            return actions(
                html,
                c,
                [
                    ("undo", Message::PLACE_UNDO),
                    ("conflict", Message::PLACE_CONFLICT),
                ],
            );
        }
        let assessment = self.assessment()?;
        assessment.describe(html, c)?;
        if matches!(assessment.fit, StorageFit::Overlength { .. }) {
            write!(
                html,
                "<label class=\"option\"><input type=\"checkbox\" \
                 name=\"override\" required \
                 aria-describedby=\"decision\">{}</label>",
                c.text(Message::PLACE_ACCEPT)?
            )?;
        }
        actions(
            html,
            c,
            [
                ("cancel", Message::PLACE_CANCEL),
                ("place", Message::PLACE_CONFIRM),
            ],
        )
    }
}

fn actions(
    html: &mut String,
    catalogue: &Catalogue,
    choices: impl IntoIterator<Item = (&'static str, Message)>,
) -> GalleryResult<()> {
    html.push_str(r#"<div class="tools">"#);
    for (action, label) in choices {
        let attributes = match action {
            "cancel" | "back" => " formnovalidate",
            "confirm" => r#" aria-describedby="effect""#,
            "place" => r#" aria-describedby="decision""#,
            _ => "",
        };
        let emphasis = match action {
            "create" | "locate" | "place" | "confirm" => r#" class="primary""#,
            _ => "",
        };
        write!(
            html,
            "<button type=\"submit\" name=\"action\" \
             value=\"{action}\"{attributes}{emphasis}>{}</button>",
            catalogue.text(label)?
        )?;
    }
    html.push_str("</div>");
    Ok(())
}

fn conflict(html: &mut String, c: &Catalogue, review: MovementReview) -> GalleryResult<()> {
    html.push_str(r#"<div class="movement">"#);
    if !matches!(review, MovementReview::Result(_)) {
        movement::comparison(html, c)?;
    }
    html.push_str("<section>");
    match review {
        MovementReview::Pending => {
            write!(
                html,
                "<h2>{}</h2><p>{}</p>",
                c.text(Message::MOVE_QUESTION)?,
                c.text(Message::MOVE_CONFLICT)?
            )?;
            actions(
                html,
                c,
                Destination::ALL.map(|choice| (choice.slug(), movement::label(choice))),
            )?;
        }
        MovementReview::Confirm(choice) => {
            let (question, effect, confirm) = movement::confirmation_text(choice);
            write!(
                html,
                r#"<h2>{}</h2><p id="effect">{}</p>"#,
                c.text(question)?,
                c.text(effect)?
            )?;
            actions(
                html,
                c,
                [("cancel", Message::MOVE_CANCEL), ("confirm", confirm)],
            )?;
        }
        MovementReview::Result(choice) => {
            let (location, effect) = movement::outcome_text(choice);
            write!(
                html,
                r#"<h2>{}</h2><div role="status"><strong>{}</strong><p>{}</p></div>"#,
                c.text(Message::MOVE_OUTCOME)?,
                c.text(location)?,
                c.text(effect)?
            )?;
        }
    }
    html.push_str("</section></div>");
    Ok(())
}
