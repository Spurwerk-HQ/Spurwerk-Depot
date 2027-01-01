// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Script-free length entry for the isolated gallery.

use std::fmt::Write;

use spwk_depot_equipment::api::{EntryError, Length};

use crate::GalleryResult;
use crate::banner;
use crate::catalogue::{Catalogue, Language, Message, escape_html};

pub(super) use crate::length_edit::Action;
use crate::length_edit::Correction;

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
        self.apply(language.mark(), input)
    }
}

pub(super) fn correction(error: EntryError) -> Message {
    Correction::for_error(error).message()
}

impl Correction {
    const fn message(self) -> Message {
        match self {
            Self::Inexact => Message::LENGTH_INEXACT,
            Self::Divisor => Message::LENGTH_DIVISOR,
            Self::Range => Message::LENGTH_MODEL_RANGE,
            Self::Limit => Message::LENGTH_LIMIT,
            Self::Syntax => Message::LENGTH_SYNTAX,
            Self::Hint => Message::LENGTH_HINT,
        }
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
<div class="lookup" role="region" aria-labelledby="length-label">
<form method="post" action="{}-length.html#length" autocomplete="off">"#,
        text(Message::LENGTH_TITLE)?,
        language.tag()
    )?;
    controls(
        &mut html,
        &catalogue,
        &field,
        matches!(result, Some(Err(_))),
        Form::Standalone,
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
    html.push_str("</div></main></body></html>\n");
    Ok(html)
}

#[derive(Clone, Copy)]
pub(super) enum Form {
    Standalone,
    Wagon,
}

pub(super) fn controls(
    html: &mut String,
    catalogue: &Catalogue,
    field: &str,
    invalid: bool,
    form: Form,
) -> GalleryResult<()> {
    let field = escape_html(field);
    let behaviour = match form {
        Form::Standalone => " required",
        Form::Wagon if invalid => " autofocus",
        Form::Wagon => "",
    };
    let text = |id| catalogue.text(id);
    let attributes = if invalid {
        r#"aria-invalid="true" aria-describedby="hint result""#
    } else {
        r#"aria-describedby="hint""#
    };
    writeln!(
        html,
        "<label id=\"length-label\" for=\"length\">{}</label>\n\
         <p class=\"hint\" id=\"hint\">{}</p>\n\
         <div class=\"tools\">\n\
         <span class=\"field-frame\"><input id=\"length\" \
         name=\"length\" type=\"text\" value=\"{field}\" \
         {attributes}{behaviour} spellcheck=\"false\"></span>\n\
         </div>\n\
         <div class=\"tools\">",
        text(Message::LENGTH_LABEL)?,
        text(Message::LENGTH_HINT)?,
    )?;
    for (action, id, message) in Action::CONTROLS {
        let emphasis = match (form, action) {
            (Form::Standalone, Action::Check) => r#" class="primary""#,
            _ => "",
        };
        writeln!(
            html,
            r#"<button type="submit" name="action" value="{id}"{emphasis}>{}</button>"#,
            text(message)?,
        )?;
    }
    html.push_str(r#"</div><p id="step-error" class="feedback error" role="status" hidden"#);
    for reason in [
        Correction::Inexact,
        Correction::Divisor,
        Correction::Range,
        Correction::Limit,
        Correction::Syntax,
        Correction::Hint,
    ] {
        write!(
            html,
            r#" {}="{}""#,
            reason.attribute(),
            text(reason.message())?
        )?;
    }
    html.push_str("></p>");
    Ok(())
}
