// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Offline gallery for synthetic vehicle inspection, box lookup and movement review.

mod assets;
mod banner;
mod boxes;
mod catalogue;
mod duplicate_page;
#[cfg(test)]
mod duplicate_tests;
mod duplicate_view;
mod fields;
#[cfg(test)]
mod filtering;
mod finder;
mod finder_view;
mod html;
mod inventory;
mod length_edit;
mod length_form;
#[cfg(test)]
mod length_tests;
mod movement;
#[cfg(test)]
mod movement_tests;
#[cfg(test)]
mod navigation_tests;
mod page;
mod placement;
#[cfg(test)]
mod placement_tests;
mod rehearsal;
#[cfg(test)]
mod rehearsal_tests;
mod results;
mod sample;
mod setup;
#[cfg(test)]
mod setup_tests;
mod track_page;
#[cfg(test)]
mod track_tests;
mod track_view;
mod view;

use std::env;
use std::error::Error;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use page::Page;

type GalleryResult<T> = Result<T, Box<dyn Error>>;

fn main() -> GalleryResult<()> {
    let mut args = env::args_os().skip(1);
    let destination = match (args.next(), args.next(), args.next()) {
        (Some(mode), Some(path), None) if mode == "--setup-pages" => {
            return setup::export(Path::new(&path));
        }
        (Some(mode), Some(path), None) if mode == "--duplicate-pages" => {
            return duplicate_view::export(Path::new(&path));
        }
        (Some(mode), Some(path), None) if mode == "--track-pages" => {
            return track_view::export(Path::new(&path));
        }
        (Some(mode), Some(path), None) if mode == "--phone-pages" => {
            return boxes::export(Path::new(&path), boxes::Sheets::Phone);
        }
        (Some(mode), Some(path), None) if mode == "--keyboard-pages" => {
            return boxes::export(Path::new(&path), boxes::Sheets::Keyboard);
        }
        (Some(mode), Some(name), None) if mode == "--render" => {
            let page = name
                .to_str()
                .and_then(Page::named)
                .ok_or("unknown sample page")?;
            io::stdout().write_all(view::render(page)?.as_bytes())?;
            return Ok(());
        }
        (Some(mode), Some(tag), None) => {
            let language = catalogue::Language::ALL
                .into_iter()
                .find(|lang| lang.tag() == tag)
                .ok_or("unknown form language")?;
            let mode = mode.to_str().ok_or("invalid form mode")?;
            if mode == "--article-search" {
                let search = finder::Search::read(io::stdin().lock())?;
                io::stdout().write_all(finder_view::render(language, &search)?.as_bytes())?;
                return Ok(());
            }
            if mode == "--wagon-trial" {
                return rehearsal::run(language, io::stdin().lock(), io::stdout().lock());
            }
            if let Some(action) = mode.strip_prefix("--length-") {
                let page = length_form::response(language, action, io::stdin().lock())?;
                io::stdout().write_all(page.as_bytes())?;
                return Ok(());
            }
            if !matches!(mode, "--check-box" | "--box-form") {
                return Err("unknown form mode".into());
            }
            let entry = if mode == "--check-box" {
                Some(boxes::read_entry(io::stdin().lock())?)
            } else {
                None
            };
            io::stdout().write_all(boxes::render(language, entry.as_deref())?.as_bytes())?;
            return Ok(());
        }
        (Some(path), None, None) if !path.as_encoded_bytes().starts_with(b"--") => {
            PathBuf::from(path)
        }
        _ => {
            return Err(concat!(
                "usage: spwk-depot-gallery <new directory> | --render <page> | ",
                "--box-form <language> | --check-box <language> | --phone-pages <new directory> | ",
                "--keyboard-pages <new directory> | --track-pages <new directory> | ",
                "--length-{form,check,less,more,down,up} <language> | --wagon-trial <language> | ",
                "--article-search <language> | --duplicate-pages <new directory> | ",
                "--setup-pages <new directory>"
            )
            .into());
        }
    };
    let pages = Page::all()
        .map(|page| view::render(page).map(|html| (destination.join(page.name()), html)))
        .collect::<GalleryResult<Vec<_>>>()?;
    fs::create_dir(&destination)?;
    for (path, page) in pages {
        fs::write(path, page)?;
    }
    assets::export(&destination)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::catalogue::Language;
    use super::page::{Page, Selection};
    use super::sample::Locomotive;
    use super::view;

    fn visible_text(language: Language) -> String {
        view::render(Page::Vehicle {
            language,
            selection: Selection::All(Locomotive::Standard),
        })
        .unwrap()
        .replace(['\u{2068}', '\u{2069}'], "")
    }

    #[test]
    fn units_stay_with_their_values_in_wrapped_headings() {
        for language in Language::ALL {
            let page = visible_text(language);
            for value in [0, 2, 4] {
                assert!(page.contains(&format!("(+{value} mm)")));
            }
            assert!(page.contains("500 mm"));
        }
    }

    #[test]
    fn every_view_offers_system_first_without_changing_form_data() {
        let pages = Page::all().map(|page| view::render(page).unwrap());
        let forms = Language::ALL.map(|lang| super::boxes::render(lang, None).unwrap());
        for html in pages.chain(forms) {
            let (banner, _) = html.split_once("<main ").unwrap();
            assert!(!banner.contains("<form"));
            assert_eq!(banner.matches(" checked").count(), 4);
            assert_choices(
                banner,
                "scheme",
                &[
                    "system",
                    "dark",
                    "light",
                    "dimmed",
                    "contrast-dark",
                    "contrast-light",
                ],
            );
        }
        let css = super::assets::STYLESHEET;
        let (dark, light) = css
            .split_once("@media (prefers-color-scheme: light)")
            .expect("system colour scheme");
        let (system_light, _) = light.split_once('}').expect("light palette");
        assert!(system_light.contains("color-scheme: light;"));
        assert!(dark.contains("color-scheme: dark;"));
        for (roles, canvas, fill, ink) in [
            (dark, "#10181E", "#B2EC5E", "#152305"),
            (system_light, "#F4F6F7", "#40216D", "#FFFFFF"),
        ] {
            assert!(
                roles.contains(&format!("--flieder-canvas: {canvas};")),
                "canvas"
            );
            assert!(
                roles.contains(&format!("--flieder-accent-fill: {fill};")),
                "action"
            );
            assert!(
                roles.contains(&format!("--flieder-on-accent: {ink};")),
                "action label"
            );
        }
        for selector in [
            "@media (prefers-contrast: more) {",
            "@media (prefers-contrast: more) and (prefers-color-scheme: light) {",
        ] {
            let (_, palette) = css.split_once(selector).expect("contrast selector");
            let (roles, _) = palette.split_once('}').expect("contrast palette");
            assert!(
                roles.contains("--flieder-accent-fill: #3C1F66;"),
                "contrast action"
            );
            assert!(
                roles.contains("--flieder-on-accent: #FFFFFF;"),
                "contrast label"
            );
        }
        let (_, dimmed) = css
            .split_once(r#"[value="dimmed"]:checked"#)
            .expect("Dimmed");
        let (dimmed, _) = dimmed.split_once('}').expect("Dimmed palette");
        assert!(dimmed.contains("--flieder-accent-fill: #58279C;"));
        assert!(dimmed.contains("--flieder-on-accent: #C9CCD0;"));
        assert!(css.contains("@media (prefers-contrast: more)"));
        let (_, paper) = css.split_once("@media print").expect("print palette");
        let (_, light) = paper
            .split_once(r#"[name="paper"][value="light"]:checked"#)
            .expect("paper palette");
        let (palette, _) = light.split_once('}').expect("light palette");
        assert!(palette.contains("--flieder-panel: #FFFFFF;"));
        assert!(light.contains("--flieder-canvas: var(--flieder-panel);"));
        assert!(paper.contains("@page flieder-portrait { size: A4 portrait; margin: 20mm; }"));
        assert!(
            paper.contains("@page flieder-landscape { size: A4 landscape; margin: 15mm 20mm; }")
        );
        let (_, forced) = css
            .split_once("@media screen and (forced-colors: active)")
            .expect("screen-only device palette");
        let (palette, _) = forced.split_once('}').expect("forced colour roles");
        assert!(palette.contains(r#"input[type="radio"][name="scheme"][value="system"]:checked"#));
        assert!(palette.contains("--flieder-canvas: Canvas;"));
        assert!(palette.contains("--flieder-text: CanvasText;"));
    }

    fn assert_choices(banner: &str, name: &str, expected: &[&str]) {
        let start = format!(r#"<fieldset class="scheme" id="{name}">"#);
        let (_, group) = banner
            .split_once(&start)
            .expect("native group for wrapping labels");
        let (body, _) = group.split_once("</fieldset>").expect("closed fieldset");
        assert!(body.contains("<legend>"));
        let field = format!(r#"<input type="radio" name="{name}" value=""#);
        let choices = body.split(&field).skip(1);
        let keys = choices.map(|item| item.split_once('"').expect("value").0);
        assert!(keys.eq(expected.iter().copied()), "choices in {name}");
        assert_eq!(body.matches(" checked").count(), 1);
        assert!(body.contains(&format!(r#"{field}{}" checked"#, expected[0])));
    }

    #[test]
    fn control_size_starts_in_automatic_and_explains_the_effective_size() {
        for page in Page::all() {
            let html = view::render(page).expect("render gallery page");
            let (banner, _) = html.split_once("<main ").expect("banner before main");
            assert_choices(
                banner,
                "density",
                &["automatic", "compact", "comfortable", "touch"],
            );
            assert_eq!(
                banner
                    .matches(r#"aria-describedby="effective-size""#)
                    .count(),
                4
            );
            assert!(banner.contains(r#"<output id="effective-size""#));
        }
    }

    #[test]
    fn paper_choices_are_separate_from_the_screen_and_start_in_light() {
        for page in Page::all() {
            let html = view::render(page).expect("render gallery page");
            let (banner, content) = html.split_once("<main ").expect("banner before main");
            assert_choices(
                banner,
                "paper",
                &["light", "dark", "contrast-light", "contrast-dark"],
            );
            assert!(content.matches(r#"class="primary""#).count() <= 1);
        }
    }

    #[test]
    fn orientation_is_independent_and_defaults_to_a4_portrait() {
        for page in Page::all() {
            let html = view::render(page).expect("render gallery page");
            let (banner, _) = html.split_once("<main ").expect("banner before main");
            assert_choices(banner, "orientation", &["portrait", "landscape"]);
        }
    }

    #[test]
    fn theme_declares_all_control_tokens_and_margin_selectors() {
        let css = super::assets::STYLESHEET;
        let (defaults, _) = css.split_once(".masthead").expect("page layout");
        let publication = include_str!("../assets/publication.css");
        let (controls, _) = css.split_once(publication).expect("shared print rules");
        assert!(!controls.contains("var(--flieder-document-paper)"));
        let (_, table) = publication.split_once(".flieder table {").expect("table");
        let (table, _) = table.split_once('}').expect("table declarations");
        assert!(table.contains("background-color: var(--flieder-document-paper)"));
        assert!(!publication.contains("light-dark("));
        assert!(defaults.contains("--document-table-rule: 0.75pt;"));
        assert!(publication.contains("border-block-start: var(--document-table-rule)"));
        for reference in css.split("var(").skip(1) {
            let (token, _) = reference.split_once([',', ')']).expect("CSS variable name");
            assert!(
                defaults.contains(&format!("{token}:")),
                "missing token {token}"
            );
        }
        for value in super::sample::ALLOWANCES {
            let trigger = format!(r#"input[name="margin"][value="{value}"]:checked"#);
            let (_, rest) = css.split_once(&trigger).unwrap();
            let (rule, _) = rest.split_once('}').unwrap();
            assert!(rule.contains("display: none"));
            let (_, targets) = rule.split_once(":is(").unwrap();
            let (selector, _) = targets.split_once(')').unwrap();
            for margin in super::sample::ALLOWANCES {
                assert_eq!(
                    selector.contains(&format!(".margin-{margin}")),
                    margin != value
                );
            }
        }
    }

    #[test]
    fn both_locales_show_the_same_vehicle_and_clearances() {
        for language in Language::ALL {
            let page = visible_text(language);
            assert!(page.contains(&format!("lang=\"{}\"", language.tag())));
            for value in [200, 208, 36, 48, 63, 70, 50, 65, 72, 40, 46] {
                assert!(page.contains(&format!("{value} mm")), "missing {value}");
            }
            assert_eq!(page.matches(r#"type="radio" name="margin""#).count(), 3);
            assert!(page.contains("value=\"2\" checked"));
            assert_eq!(page.matches("<caption>").count(), 2);
            assert!(!page.contains("<script"));
            assert!(!page.contains("https:"));
        }
    }
}
