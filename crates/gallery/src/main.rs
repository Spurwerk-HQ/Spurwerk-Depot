// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Offline gallery for synthetic vehicle inspection, box lookup and movement review.

mod assets;
mod banner;
mod boxes;
mod catalogue;
mod fields;
#[cfg(test)]
mod filtering;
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
mod view;

use std::env;
use std::error::Error;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

use page::Page;

type GalleryResult<T> = Result<T, Box<dyn Error>>;

fn main() -> GalleryResult<()> {
    let mut args = env::args_os().skip(1);
    let destination = match (args.next(), args.next(), args.next()) {
        (Some(mode), Some(path), None) if mode == "--phone-pages" => {
            return boxes::export(std::path::Path::new(&path), boxes::Sheets::Phone);
        }
        (Some(mode), Some(path), None) if mode == "--keyboard-pages" => {
            return boxes::export(std::path::Path::new(&path), boxes::Sheets::Keyboard);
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
                "--keyboard-pages <new directory> | ",
                "--length-{form,check,less,more,down,up} <language> | --wagon-trial <language>"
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
            assert!(banner.contains(r#"name="scheme" value="system" checked"#));
            assert_eq!(banner.matches(" checked").count(), 1);
            let choices = banner
                .split(r#"name="scheme" value=""#)
                .skip(1)
                .map(|field| field.split_once('"').expect("quoted scheme value").0);
            assert!(
                choices.eq([
                    "system",
                    "dark",
                    "light",
                    "dimmed",
                    "contrast-dark",
                    "contrast-light",
                ]),
                "unexpected colour scheme order in {banner}"
            );
        }
        let css = super::assets::STYLESHEET;
        let (defaults, _) = css.split_once("@media").expect("responsive appearances");
        let (dark, _) = defaults
            .split_once("color-scheme: light;")
            .expect("light mode");
        assert!(dark.contains("color-scheme: dark;"));
        assert!(dark.contains("--flieder-canvas: #14121B;"));
        assert!(css.contains("@media (prefers-contrast: more)"));
        assert!(css.contains("@media (forced-colors: active)"));
    }

    #[test]
    fn paper_choices_are_separate_from_the_screen_and_start_in_light() {
        for page in Page::all() {
            let html = view::render(page).unwrap();
            let (banner, content) = html.split_once("<main ").unwrap();
            let (_, print) = banner.split_once(r#"<select id="paper">"#).unwrap();
            let (options, _) = print.split_once("</select>").unwrap();
            assert!(
                options
                    .split(r#"<option value=""#)
                    .skip(1)
                    .map(|field| field.split_once('"').unwrap().0)
                    .eq(["light", "dark", "contrast-light", "contrast-dark"])
            );
            assert!(!options.contains(" selected"));
            assert!(content.matches(r#"class="primary""#).count() <= 1);
        }
    }

    #[test]
    fn theme_declares_all_control_tokens_and_margin_selectors() {
        let css = super::assets::STYLESHEET;
        let (defaults, _) = css.split_once(".masthead").expect("page layout");
        for reference in css.split("var(").skip(1) {
            let (token, _) = reference.split_once(')').unwrap();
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
