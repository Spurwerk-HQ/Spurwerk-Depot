// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Local stock overview, transfer preview and confirmed sample balances.

use std::fmt::Write;
use std::fs;
use std::path::Path;

use crate::GalleryResult;
use crate::assets;
use crate::banner;
use crate::catalogue::{Catalogue, Language, Message};
use crate::track_page::{Counts, Direction, PER_BOX, TrackPage};

pub(super) fn export(directory: &Path) -> GalleryResult<()> {
    fs::create_dir(directory)?;
    for language in Language::ALL {
        for state in TrackPage::all() {
            let html = render(language, state)?;
            fs::write(directory.join(state.name(language)), html)?;
        }
    }
    assets::export(directory)?;
    Ok(())
}

fn direction(way: Direction) -> Message {
    match way {
        Direction::ToA => Message::TRACK_BA,
        Direction::ToB => Message::TRACK_AB,
    }
}

pub(super) fn render(language: Language, state: TrackPage) -> GalleryResult<String> {
    let counts = state.counts()?;
    let catalogue = Catalogue::load(language)?;
    let text = |id| catalogue.text(id);
    let title = match state {
        TrackPage::Overview => Message::TRACK_ARTICLE,
        TrackPage::Choose(_) => Message::TRACK_AMOUNT,
        TrackPage::Review(..) => Message::TRACK_REVIEW,
        TrackPage::Result(..) => Message::TRACK_DONE,
    };
    let mut html = banner::start(language, &catalogue, title, |choice| state.name(choice))?;
    write!(
        html,
        r#"<header class="intro"><p class="eyebrow">{}</p>
<h1 id="result" tabindex="-1">{}</h1></header><div class="movement inspector">"#,
        text(Message::TRACK_SAMPLE)?,
        text(title)?
    )?;
    balances(&mut html, &catalogue, &counts, state)?;
    match state {
        TrackPage::Overview => {
            choices(&mut html, &text(Message::TRACK_MOVE)?)?;
            for way in Direction::ALL {
                let url = TrackPage::Choose(way).name(language);
                write!(
                    html,
                    r#"<a href="{url}#transfer">{}</a>"#,
                    text(direction(way))?
                )?;
            }
            html.push_str("</nav></section>");
        }
        TrackPage::Choose(way) => {
            choices(&mut html, &text(direction(way))?)?;
            for n in 1..=PER_BOX {
                let url = TrackPage::Review(way, n).name(language);
                let label = catalogue.with_value(Message::TRACK_PIECES, n)?;
                write!(html, r#"<a href="{url}#result">{label}</a>"#)?;
            }
            html.push_str("</nav>");
            back(&mut html, language, &text(Message::TRACK_CANCEL)?)?;
            html.push_str("</section>");
        }
        TrackPage::Review(way, count) => {
            let result = TrackPage::Result(way, count).name(language);
            write!(
                html,
                r#"<section aria-labelledby="confirm">
<h2 id="confirm">{}</h2><p id="amount">{}</p>
<form class="tools" method="get" action="{result}#result" aria-labelledby="confirm">"#,
                text(direction(way))?,
                catalogue.with_value(Message::TRACK_PIECES, count)?
            )?;
            back(&mut html, language, &text(Message::TRACK_CANCEL)?)?;
            write!(
                html,
                r#"<button type="submit" class="primary"
 aria-describedby="amount">{}</button>
</form></section>"#,
                text(Message::TRACK_CONFIRM)?
            )?;
        }
        TrackPage::Result(..) => back(&mut html, language, &text(Message::TRACK_RESTART)?)?,
    }
    html.push_str("</div></main></body></html>\n");
    Ok(html)
}

fn balances(
    html: &mut String,
    catalogue: &Catalogue,
    counts: &Counts,
    state: TrackPage,
) -> GalleryResult<()> {
    let text = |id| catalogue.text(id);
    let title = match state {
        TrackPage::Overview => Message::TRACK_PLACES,
        TrackPage::Choose(_) | TrackPage::Review(..) | TrackPage::Result(..) => {
            Message::TRACK_ARTICLE
        }
    };
    write!(
        html,
        r#"<section aria-labelledby="stock"><h2 id="stock">{}</h2>"#,
        text(title)?
    )?;
    let preview = matches!(state, TrackPage::Review(..));
    if preview {
        write!(html, "<p>{}</p>", text(Message::TRACK_BEFORE)?)?;
    }
    write!(
        html,
        r#"<dl class="metrics"><div><dt>{}</dt><dd>{}</dd></div>"#,
        text(Message::TRACK_TOTAL)?,
        counts.total
    )?;
    for (id, count) in [(Message::TRACK_A, counts.a), (Message::TRACK_B, counts.b)] {
        write!(html, "<div><dt>{}</dt><dd>", text(id)?)?;
        if preview {
            write!(html, "{PER_BOX} → ")?;
        }
        write!(html, "{count}</dd></div>")?;
    }
    write!(
        html,
        "<div><dt>{}</dt><dd>{}</dd></div></dl></section>",
        text(Message::TRACK_REST)?,
        counts.unassigned
    )?;
    Ok(())
}

fn choices(html: &mut String, title: &str) -> GalleryResult<()> {
    write!(
        html,
        r#"<section aria-labelledby="transfer">
<h2 id="transfer" tabindex="-1">{title}</h2>
<nav class="choices" aria-labelledby="transfer">"#
    )?;
    Ok(())
}

fn back(html: &mut String, language: Language, label: &str) -> GalleryResult<()> {
    let url = TrackPage::Overview.name(language);
    write!(html, r#"<a href="{url}#transfer">{label}</a>"#)?;
    Ok(())
}
