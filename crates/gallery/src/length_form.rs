// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Script-free length entry for the isolated gallery.

use std::fmt::Write;

use spwk_depot_equipment::api::{EntryError, Length, LengthError};

use crate::GalleryResult;
use crate::banner;
use crate::catalogue::{Catalogue, Language, Message, escape_html};

const FINE_UM: u32 = 100;
const COARSE_UM: u32 = 1_000;

#[derive(Clone, Copy)]
pub(super) enum Action {
    Check,
    Less,
    More,
    PageDown,
    PageUp,
}

impl Action {
    const CONTROLS: [(Self, &'static str, Message); 5] = [
        (Self::Check, "check", Message::LENGTH_CHECK),
        (Self::Less, "less", Message::LENGTH_LESS),
        (Self::More, "more", Message::LENGTH_MORE),
        (Self::PageDown, "down", Message::LENGTH_DOWN),
        (Self::PageUp, "up", Message::LENGTH_UP),
    ];

    pub(super) fn named(name: &str) -> GalleryResult<Self> {
        Self::CONTROLS
            .into_iter()
            .find_map(|(action, id, _)| (id == name).then_some(action))
            .ok_or_else(|| "unknown length control".into())
    }

    pub(super) fn evaluate(self, language: Language, input: &str) -> Result<Length, EntryError> {
        let value = Length::parse_entry(input, language.mark())?;
        let range = EntryError::Length(LengthError::OutOfRange);
        let step = |amount| Length::from_micrometres(amount).ok_or(range);
        match self {
            Self::Check => Some(value),
            Self::Less => value.checked_sub(step(FINE_UM)?),
            Self::More => value.checked_add(step(FINE_UM)?),
            Self::PageDown => value.checked_sub(step(COARSE_UM)?),
            Self::PageUp => value.checked_add(step(COARSE_UM)?),
        }
        .ok_or(range)
    }
}

pub(super) fn correction(error: EntryError) -> Message {
    match error {
        EntryError::Length(reason) => match reason {
            LengthError::Inexact => Message::LENGTH_INEXACT,
            LengthError::ZeroDenominator => Message::LENGTH_DIVISOR,
            LengthError::OutOfRange => Message::LENGTH_RANGE,
            _ => Message::LENGTH_HINT,
        },
        EntryError::TooLong | EntryError::RatioLimit => Message::LENGTH_LIMIT,
        EntryError::Syntax => Message::LENGTH_SYNTAX,
        _ => Message::LENGTH_HINT,
    }
}

pub(super) fn response(
    language: Language,
    action: &str,
    input: impl std::io::Read,
) -> GalleryResult<String> {
    if action == "form" {
        return render(language, None);
    }
    let action = Action::named(action)?;
    let value = crate::fields::single(input, crate::fields::VALUE_BYTES)?;
    render(language, Some((action, &value)))
}

pub(super) fn render(language: Language, request: Option<(Action, &str)>) -> GalleryResult<String> {
    let catalogue = Catalogue::load(language)?;
    let text = |id| catalogue.text(id);
    let mut html = banner::start(language, &catalogue, Message::LENGTH_TITLE, |choice| {
        format!("{}-length.html", choice.tag())
    })?;
    let (field, result) = if let Some((action, input)) = request {
        let result = action.evaluate(language, input);
        let field = match (action, result) {
            (Action::Check, _) | (_, Err(_)) => input.to_owned(),
            (_, Ok(value)) => language.millimetres(value),
        };
        (field, Some(result))
    } else {
        (String::new(), None)
    };
    writeln!(
        html,
        r#"<header class="intro"><h1>{}</h1></header>
<section class="lookup" aria-labelledby="length-label">
<form method="post" action="{}-length.html#length" autocomplete="off">"#,
        text(Message::LENGTH_TITLE)?,
        language.tag()
    )?;
    controls(
        &mut html,
        &catalogue,
        &field,
        matches!(result, Some(Err(_))),
        Requirement::Required,
    )?;
    html.push_str("</form>");
    if let Some(outcome) = result {
        match outcome {
            Ok(value) => write!(
                html,
                r#"<p id="result" class="feedback" role="status">{}</p>"#,
                catalogue.with_length(Message::LENGTH_RESULT, value)?,
            )?,
            Err(error) => banner::error(&mut html, &catalogue, correction(error))?,
        }
    }
    html.push_str("</section></main></body></html>\n");
    Ok(html)
}

#[derive(Clone, Copy)]
pub(super) enum Requirement {
    Required,
    Optional,
}

pub(super) fn controls(
    html: &mut String,
    catalogue: &Catalogue,
    field: &str,
    invalid: bool,
    requirement: Requirement,
) -> GalleryResult<()> {
    let field = escape_html(field);
    let required = match requirement {
        Requirement::Required => " required",
        Requirement::Optional => "",
    };
    let text = |id| catalogue.text(id);
    let attributes = if invalid {
        r#"aria-invalid="true" aria-describedby="hint result""#
    } else {
        r#"aria-describedby="hint""#
    };
    writeln!(
        html,
        r#"<label id="length-label" for="length">{}</label>
<p class="hint" id="hint">{}</p>
<div class="tools">
<input id="length" name="length" type="text" value="{field}" {attributes}{required} spellcheck="false">
</div>
<div class="tools">"#,
        text(Message::LENGTH_LABEL)?,
        text(Message::LENGTH_HINT)?,
    )?;
    for (_, id, message) in Action::CONTROLS {
        writeln!(
            html,
            r#"<button type="submit" name="action" value="{id}">{}</button>"#,
            text(message)?,
        )?;
    }
    html.push_str("</div>");
    Ok(())
}
