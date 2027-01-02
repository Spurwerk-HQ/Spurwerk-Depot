// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Script-free rehearsal of local setup without credentials or stored state.

use std::fmt::Write;
use std::path::Path;

use crate::GalleryResult;
use crate::assets;
use crate::banner;
use crate::catalogue::{Catalogue, Language, Message};

#[derive(Clone, Copy)]
pub(super) enum Step {
    Proof,
    Review,
    Inventory,
    AdminOnly,
    Private,
    Expired,
    Cancelled,
}

impl Step {
    pub(super) const ALL: [Self; 7] = [
        Self::Proof,
        Self::Review,
        Self::Inventory,
        Self::AdminOnly,
        Self::Private,
        Self::Expired,
        Self::Cancelled,
    ];

    #[must_use]
    pub(super) fn file(self, language: Language) -> String {
        let suffix = match self {
            Self::Proof => "",
            Self::Review => "-review",
            Self::Inventory => "-inventory",
            Self::AdminOnly => "-server",
            Self::Private => "-private",
            Self::Expired => "-expired",
            Self::Cancelled => "-cancelled",
        };
        format!("{}-setup{suffix}.html", language.tag())
    }

    fn content(self) -> Content {
        match self {
            Self::Proof => Content {
                title: Message::SETUP_PROOF,
                heading: Message::SETUP_LOCAL,
                body: Message::SETUP_INSTRUCTIONS,
            },
            Self::Review => Content {
                title: Message::SETUP_REVIEW,
                heading: Message::SETUP_ACCOUNT,
                body: Message::SETUP_RIGHTS,
            },
            Self::Inventory => Content {
                title: Message::SETUP_INVENTORY,
                heading: Message::SETUP_READY,
                body: Message::SETUP_OFFER,
            },
            Self::AdminOnly => Content {
                title: Message::SETUP_DONE,
                heading: Message::SETUP_ACCOUNT,
                body: Message::SETUP_SERVER,
            },
            Self::Private => Content {
                title: Message::SETUP_DONE,
                heading: Message::SETUP_ACCOUNT,
                body: Message::SETUP_PRIVATE,
            },
            Self::Expired => Content {
                title: Message::SETUP_EXPIRED,
                heading: Message::SETUP_UNCHANGED,
                body: Message::SETUP_RETRY,
            },
            Self::Cancelled => Content {
                title: Message::SETUP_CANCELLED,
                heading: Message::SETUP_UNCHANGED,
                body: Message::SETUP_DISCARD,
            },
        }
    }
}

struct Content {
    title: Message,
    heading: Message,
    body: Message,
}

pub(super) fn export(directory: &Path) -> GalleryResult<()> {
    assets::export_pages(directory, || Step::ALL.into_iter(), Step::file, render)
}

pub(super) fn render(language: Language, step: Step) -> GalleryResult<String> {
    let catalogue = Catalogue::load(language)?;
    let content = step.content();
    let mut html = banner::inspector(
        language,
        &catalogue,
        content.title,
        Message::SETUP_SAMPLE,
        |locale| step.file(locale),
    )?;
    write!(
        html,
        r#"<section><h2 id="setup-heading">{}</h2><p>{}</p><nav aria-labelledby="setup-heading">"#,
        catalogue.text(content.heading)?,
        catalogue.text(content.body)?
    )?;
    actions(&mut html, &catalogue, language, step)?;
    html.push_str("</nav></section></div></main></body></html>\n");
    Ok(html)
}

fn actions(
    html: &mut String,
    catalogue: &Catalogue,
    language: Language,
    step: Step,
) -> GalleryResult<()> {
    let link = |html: &mut String, page: Step, message| -> GalleryResult<()> {
        write!(
            html,
            r#"<a href="{}#result">{}</a>"#,
            page.file(language),
            catalogue.text(message)?
        )?;
        Ok(())
    };
    let (destination, action) = match step {
        Step::Proof => (Step::Review, Message::SETUP_VALID),
        Step::Review => (Step::Inventory, Message::SETUP_CONFIRM),
        Step::Inventory => (Step::Private, Message::SETUP_CREATE),
        Step::AdminOnly | Step::Private | Step::Expired | Step::Cancelled => {
            return link(html, Step::Proof, Message::SETUP_RESTART);
        }
    };
    write!(
        html,
        r#"<form class="tools" method="get" action="{}#result" aria-labelledby="setup-action">"#,
        destination.file(language)
    )?;
    if matches!(step, Step::Inventory) {
        link(html, Step::AdminOnly, Message::SETUP_SKIP)?;
    } else {
        link(html, Step::Cancelled, Message::SETUP_CANCEL)?;
        link(html, Step::Expired, Message::SETUP_EXPIRE)?;
    }
    write!(
        html,
        r#"<button id="setup-action" type="submit" class="primary">{}</button></form>"#,
        catalogue.text(action)?
    )?;
    Ok(())
}
