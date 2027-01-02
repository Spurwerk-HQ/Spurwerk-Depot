// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Local duplicate comparison, reviewed target and explicit confirmation.

use std::fmt::Write;
use std::path::Path;

use crate::GalleryResult;
use crate::assets;
use crate::banner;
use crate::catalogue::{Catalogue, Language, Message};
use crate::duplicate_page::{Choices, DuplicatePage, Side};

const GTIN: &str = "00120340";
const SOURCE_NUMBER: &str = "000-73";
const TARGET: &str = "A-024";
const SOURCE: &str = "A-017";

pub(super) fn export(directory: &Path) -> GalleryResult<()> {
    assets::export_pages(directory, DuplicatePage::all, DuplicatePage::file, render)
}

pub(super) fn render(language: Language, page: DuplicatePage) -> GalleryResult<String> {
    let catalogue = Catalogue::load(language)?;
    let title = match page {
        DuplicatePage::Compare(..) => Message::PAIR_COMPARE,
        DuplicatePage::Preview(_) => Message::PAIR_PREVIEW,
        DuplicatePage::Joined(_) => Message::PAIR_JOINED,
    };
    let html = banner::inspector(
        language,
        &catalogue,
        title,
        Message::PAIR_SAMPLE,
        |locale| page.file(locale),
    )?;
    let mut view = Comparison {
        page,
        language,
        catalogue,
        html,
    };
    match page {
        DuplicatePage::Compare(name, number) => view.compare(name, number)?,
        DuplicatePage::Preview(choices) => {
            view.target(choices)?;
            view.confirmation(choices)?;
        }
        DuplicatePage::Joined(choices) => {
            view.target(choices)?;
            write!(
                view.html,
                "<section><h2>{}</h2><p>{}</p>",
                view.catalogue.with_text(Message::PAIR_SOURCE, SOURCE)?,
                view.catalogue.text(Message::PAIR_LINKS)?
            )?;
            view.link(DuplicatePage::START, Message::PAIR_RESET)?;
            view.html.push_str("</section>");
        }
    }
    view.html.push_str("</div></main></body></html>\n");
    Ok(view.html)
}

struct Comparison {
    page: DuplicatePage,
    language: Language,
    catalogue: Catalogue,
    html: String,
}

impl Comparison {
    fn compare(&mut self, name: Option<Side>, number: Option<Side>) -> GalleryResult<()> {
        self.article(
            Side::Source.designation(),
            Side::Source,
            Message::PAIR_SOURCE,
            SOURCE,
            None,
        )?;
        self.article(
            Side::Target.designation(),
            Side::Target,
            Message::PAIR_TARGET,
            TARGET,
            None,
        )?;
        write!(
            self.html,
            r#"<section><h2>{}</h2><dl class="metrics">"#,
            self.catalogue.text(Message::PAIR_SAME)?
        )?;
        self.metric(Message::FIND_BARCODE, GTIN)?;
        self.html.push_str("</dl></section>");
        self.open_choices(Message::PAIR_NAME, "designation")?;
        for side in Side::ALL {
            let label = match side {
                Side::Source => Message::PAIR_TAKE,
                Side::Target => Message::PAIR_KEEP,
            };
            self.option(
                DuplicatePage::Compare(Some(side), number),
                "designation",
                &self.catalogue.with_text(label, side.designation())?,
            )?;
        }
        self.html.push_str("</nav></section>");
        self.open_choices(Message::PAIR_NUMBER, "number")?;
        for side in Side::ALL {
            let label = match side {
                Side::Source => self.catalogue.with_text(Message::PAIR_ADD, SOURCE_NUMBER)?,
                Side::Target => self.catalogue.text(Message::PAIR_SKIP)?,
            };
            self.option(DuplicatePage::Compare(name, Some(side)), "number", &label)?;
        }
        self.html.push_str("</nav></section><div class=\"tools\">");
        if name.is_some() || number.is_some() {
            self.link(DuplicatePage::START, Message::PAIR_CANCEL)?;
        }
        if let (Some(name), Some(number)) = (name, number) {
            self.link(
                DuplicatePage::Preview(Choices { name, number }),
                Message::PAIR_OPEN,
            )?;
        } else {
            write!(
                self.html,
                "<p>{}</p>",
                self.catalogue.text(Message::PAIR_PENDING)?
            )?;
        }
        self.html.push_str("</div>");
        Ok(())
    }

    fn open_choices(&mut self, title: Message, anchor: &str) -> GalleryResult<()> {
        write!(
            self.html,
            r#"<section class="pair-choice"><h2 id="{anchor}" tabindex="-1">{}</h2>
<nav class="choices" aria-labelledby="{anchor}">"#,
            self.catalogue.text(title)?
        )?;
        Ok(())
    }

    fn option(&mut self, next: DuplicatePage, anchor: &str, label: &str) -> GalleryResult<()> {
        if self.page == next {
            write!(
                self.html,
                r#"<strong aria-current="true">{label} ({})</strong>"#,
                self.catalogue.text(Message::FIND_SELECTED)?
            )?;
        } else {
            write!(
                self.html,
                r#"<a href="{}#{anchor}">{label}</a>"#,
                next.file(self.language)
            )?;
        }
        Ok(())
    }

    fn target(&mut self, choices: Choices) -> GalleryResult<()> {
        self.article(
            choices.name.designation(),
            choices.number,
            Message::PAIR_TARGET,
            TARGET,
            Some(GTIN),
        )
    }

    fn article(
        &mut self,
        designation: &str,
        number: Side,
        heading: Message,
        id: &str,
        gtin: Option<&str>,
    ) -> GalleryResult<()> {
        write!(
            self.html,
            r#"<section><h2>{}</h2><dl class="metrics">"#,
            self.catalogue.with_text(heading, id)?
        )?;
        self.metric(Message::FIND_ITEM, designation)?;
        match number {
            Side::Source => self.metric(Message::FIND_NUMBER, SOURCE_NUMBER)?,
            Side::Target => self.metric(
                Message::FIND_NUMBER,
                &self.catalogue.text(Message::PAIR_EMPTY)?,
            )?,
        }
        if let Some(value) = gtin {
            self.metric(Message::FIND_BARCODE, value)?;
        }
        self.html.push_str("</dl></section>");
        Ok(())
    }

    fn metric(&mut self, label: Message, value: &str) -> GalleryResult<()> {
        write!(
            self.html,
            "<div><dt>{}</dt><dd>{value}</dd></div>",
            self.catalogue.text(label)?
        )?;
        Ok(())
    }

    fn link(&mut self, next: DuplicatePage, label: Message) -> GalleryResult<()> {
        write!(
            self.html,
            r#"<a href="{}#result">{}</a>"#,
            next.file(self.language),
            self.catalogue.text(label)?
        )?;
        Ok(())
    }

    fn confirmation(&mut self, choices: Choices) -> GalleryResult<()> {
        let next = DuplicatePage::Joined(choices).file(self.language);
        write!(
            self.html,
            r#"<section><h2>{}</h2><p>{}</p>
<form class="tools" method="get" action="{next}#result" aria-labelledby="merge-action">"#,
            self.catalogue.with_text(Message::PAIR_SOURCE, SOURCE)?,
            self.catalogue.text(Message::PAIR_LINKS)?
        )?;
        self.link(DuplicatePage::START, Message::PAIR_CANCEL)?;
        self.link(
            DuplicatePage::Compare(Some(choices.name), Some(choices.number)),
            Message::PAIR_CHANGE,
        )?;
        write!(
            self.html,
            r#"<button id="merge-action" type="submit" class="primary">{}</button>
</form></section>"#,
            self.catalogue.merge_label(SOURCE, TARGET)?
        )?;
        Ok(())
    }
}
