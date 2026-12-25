// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Checks the complete set of routes and the resulting localised vehicle selections.

use crate::catalogue::Language;
use crate::page::Page;
use crate::view;

fn html(name: &str) -> String {
    let page = Page::named(name).expect("known sample");
    view::render(page)
        .unwrap()
        .replace(['\u{2068}', '\u{2069}'], "")
}

#[test]
fn the_filtered_page_matches_the_installation_sample() {
    let page = Page::named("de-DE-fitted.html").expect("known filtered gallery route");
    let rendered = view::render(page).expect("render the installation sample");
    assert_eq!(rendered, include_str!("../tests/de-DE-fitted.html"));
}

#[test]
fn the_filter_only_shows_fitted_drives_in_each_language() {
    for language in Language::ALL {
        let tag = language.tag();
        let all = html(&format!("{tag}.html"));
        let filtered = html(&format!("{tag}-fitted.html"));
        let (plural, singular) = match language {
            Language::English => ("2 locomotives", "1 locomotive"),
            Language::German => ("2 Lokomotiven", "1 Lokomotive"),
        };
        assert!(all.contains(plural));
        assert!(all.contains(&format!(r#"method="get" action="{tag}-fitted.html""#)));
        assert!(all.contains("H0-002"));
        assert!(filtered.contains(singular));
        assert!(filtered.contains("H0-001"));
        assert!(!filtered.contains("H0-002"));
        assert!(filtered.contains(&format!(r#"method="get" action="{tag}.html""#)));
        for choice in Language::ALL {
            let route = format!(r#"href="{}-fitted.html""#, choice.tag());
            assert!(filtered.contains(&route));
        }
    }
}

#[test]
fn selecting_the_second_vehicle_preserves_the_article_default() {
    for language in Language::ALL {
        let tag = language.tag();
        let selected = html(&format!("{tag}-002.html"));
        let initial = html(&format!("{tag}.html"));
        let (label, inherited) = match language {
            Language::English => ("Measured on this locomotive", "Article default"),
            Language::German => ("An dieser Lok gemessen", "Artikelwert"),
        };
        assert!(selected.contains(label));
        assert!(selected.contains("212 mm"));
        assert!(initial.contains(inherited));
        assert!(initial.contains("208 mm"));
        assert!(!initial.contains("212 mm"));
        for page in [selected, initial] {
            assert!(page.contains("200 mm"));
            assert!(page.contains("36 mm"));
            assert_eq!(page.matches(r#"aria-current="true""#).count(), 1);
            assert!(!page.contains("<script"));
        }
    }
}

#[test]
fn request_names_are_an_exact_closed_set() {
    for page in Page::all() {
        assert_eq!(Page::named(&page.name()), Some(page));
    }
    assert_eq!(Page::all().count(), 62);
    for other in [
        "../en-GB.html",
        "de-DE.html?",
        "en-GB.html#id",
        "en-GB-003.html",
        "en-GB-move-result.html",
        "de-DE-move-layout.html?confirm",
        "",
    ] {
        assert_eq!(Page::named(other), None);
    }
}

#[test]
fn the_wagon_distinguishes_unknown_measurements_from_inapplicable_ones() {
    for language in Language::ALL {
        let tag = language.tag();
        let initial = html(&format!("{tag}.html"));
        let target = format!(r#"id="wagon" href="{tag}-wagon.html#measured""#);
        assert!(initial.contains(&target), "missing {target}");
        let wagon = html(&format!("{tag}-wagon.html"));
        for choice in Language::ALL {
            assert!(wagon.contains(&format!(r#"href="{}-wagon.html""#, choice.tag())));
        }
        assert!(wagon.contains(&format!(r#"href="{tag}.html#wagon""#)));
        assert!(wagon.contains(r#"id="measured" tabindex="-1""#));
        assert!(wagon.contains("H0-003"));
        for absent in ["<script", "://", "<form", "0 mm", "H0-001", "H0-002"] {
            assert!(!wagon.contains(absent), "{absent} in {tag}");
        }
        let rows = match language {
            Language::English => [
                ("Length over buffers", "Not applicable"),
                ("Length over couplings", "124 mm"),
                ("Maximum width", "Unknown"),
                ("Running height", "38 mm"),
                ("Height on the wire", "Not applicable"),
                ("Height fully extended", "Not applicable"),
            ],
            Language::German => [
                ("Länge über Puffer", "Entfällt"),
                ("Länge über Kupplungen", "124 mm"),
                ("Größte Fahrzeugbreite", "Unbekannt"),
                ("Höhe im Fahrbetrieb", "38 mm"),
                ("Höhe am Fahrdraht", "Entfällt"),
                ("Höhe voll ausgefahren", "Entfällt"),
            ],
        };
        for (label, value) in rows {
            let pair = format!("<dt>{label}</dt><dd>{value}</dd>");
            assert!(wagon.contains(&pair), "missing {pair}");
        }
    }
}

#[test]
fn the_unmeasured_right_curve_never_inherits_a_left_or_straight_opening() {
    for language in Language::ALL {
        let (curve, unknown) = match language {
            Language::English => ("Right curve", "Unknown"),
            Language::German => ("Rechtsbogen", "Unbekannt"),
        };
        let tag = language.tag();
        for suffix in ["", "-002", "-fitted"] {
            let page = html(&format!("{tag}{suffix}.html"));
            let (_, row) = page
                .split_once(&format!("{curve}, R = 500 mm</th>"))
                .unwrap();
            let (widths, _) = row.split_once("</tr>").unwrap();
            assert_eq!(widths, format!(r#"<td colspan="3">{unknown}</td>"#));
            assert!(page.contains("<td>24 mm</td><td>22 mm</td><td>46 mm</td>"));
            assert!(page.contains("<td>20 mm</td><td>20 mm</td><td>40 mm</td>"));
        }
    }
}

#[test]
fn results_sort_resolved_vehicle_lengths_separately_from_numbers() {
    for language in Language::ALL {
        let tag = language.tag();
        for (suffix, order, expected, next) in [
            ("", "ascending", ["001", "002", "003", "004"], "-reverse"),
            ("-reverse", "descending", ["004", "003", "002", "001"], ""),
            (
                "-length",
                "ascending",
                ["003", "001", "002", "004"],
                "-length-reverse",
            ),
            (
                "-length-reverse",
                "descending",
                ["002", "001", "003", "004"],
                "-length",
            ),
        ] {
            let page = html(&format!("{tag}-results{suffix}.html"));
            let (_, rows) = page.split_once("<tbody>").unwrap();
            let numbers: Vec<_> = rows
                .split("<tr>")
                .skip(1)
                .map(|row| row.split_once("H0-").unwrap().1.split('"').next().unwrap())
                .collect();
            assert_eq!(numbers, expected);
            assert_eq!(page.matches("aria-sort=").count(), 1);
            let (_, active) = page.split_once(&format!(r#"aria-sort="{order}""#)).unwrap();
            let (header, _) = active.split_once("</th>").unwrap();
            assert!(header.contains(&format!(r#"action="{tag}-results{next}.html#sort-"#)));
            for item in Language::ALL {
                assert!(page.contains(&format!(r#"href="{}-results{suffix}.html""#, item.tag())));
            }
        }
    }
}

#[test]
fn headers_name_the_current_order_and_buttons_describe_the_next_action() {
    for (name, current, other, action) in [
        (
            "en-GB-results",
            "Number, ascending",
            "Length",
            "Number, sort highest first",
        ),
        (
            "en-GB-results-reverse",
            "Number, descending",
            "Length",
            "Number, sort lowest first",
        ),
        (
            "en-GB-results-length",
            "Length, ascending",
            "Number",
            "Length, sort longest first",
        ),
        (
            "en-GB-results-length-reverse",
            "Length, descending",
            "Number",
            "Length, sort shortest first",
        ),
        (
            "de-DE-results",
            "Nummer, aufsteigend",
            "Länge",
            "Nummer absteigend sortieren",
        ),
        (
            "de-DE-results-reverse",
            "Nummer, absteigend",
            "Länge",
            "Nummer aufsteigend sortieren",
        ),
        (
            "de-DE-results-length",
            "Länge, aufsteigend",
            "Nummer",
            "Länge absteigend sortieren",
        ),
        (
            "de-DE-results-length-reverse",
            "Länge, absteigend",
            "Nummer",
            "Länge aufsteigend sortieren",
        ),
    ] {
        let page = html(&format!("{name}.html"));
        let (_, sorted) = page.split_once("aria-sort=").unwrap();
        let (header, _) = sorted.split_once("</th>").unwrap();
        assert!(
            header.contains(&format!(r#"aria-label="{current}">"#)),
            "{name}"
        );
        assert!(
            header.contains(&format!(r#"aria-label="{action}""#)),
            "{name}"
        );
        assert!(
            page.contains(&format!(r#"<th scope="col" aria-label="{other}">"#)),
            "{name}"
        );
    }
}

#[test]
fn results_have_named_controls_and_local_destinations_without_a_script() {
    for language in Language::ALL {
        let tag = language.tag();
        let page = html(&format!("{tag}-results.html"));
        assert!(html(&format!("{tag}.html")).contains(&format!(r#"href="{tag}-results.html""#)));
        assert!(page.contains("<caption>"));
        assert_eq!(page.matches(r#"scope="col""#).count(), 3);
        assert_eq!(page.matches(r#"scope="row""#).count(), 4);
        assert_eq!(page.matches(r#"type="checkbox""#).count(), 4);
        assert_eq!(page.matches(r#"type="submit""#).count(), 2);
        for (number, target, mm) in [
            ("001", "", 208),
            ("002", "-002", 212),
            ("003", "-wagon", 124),
        ] {
            let (_, row) = page
                .split_once(&format!(r#"id="pick-H0-{number}""#))
                .unwrap();
            let (row, _) = row.split_once("</tr>").unwrap();
            assert!(row.contains(&format!(r#"aria-labelledby="pick row-H0-{number}""#)));
            assert!(row.contains(&format!(
                r#"href="{tag}{target}.html#measured">H0-{number}</a>"#
            )));
            assert!(row.contains(&format!("{mm} mm")));
        }
        assert!(!page.contains("<script"));
    }
}

#[test]
fn an_unmeasured_individual_is_not_a_zero_length_or_the_other_wagons_measurement() {
    for language in Language::ALL {
        let tag = language.tag();
        let missing = match language {
            Language::English => "Unknown",
            Language::German => "Unbekannt",
        };
        for suffix in ["", "-reverse", "-length", "-length-reverse"] {
            let page = html(&format!("{tag}-results{suffix}.html"));
            let (_, row) = page
                .split_once(r#"id="pick-H0-004""#)
                .expect("second example");
            let (row, _) = row.split_once("</tr>").expect("complete row");
            assert!(row.contains(&format!(
                r#"href="{tag}-004-wagon.html#measured">H0-004</a>"#
            )));
            assert!(row.contains(&format!("<td>{missing}</td>")));
        }
        let first = html(&format!("{tag}-wagon.html"));
        let second = html(&format!("{tag}-004-wagon.html"));
        for page in [&first, &second] {
            assert!(page.contains("007-B"));
            assert!(page.contains(match language {
                Language::English => "Goods wagon",
                Language::German => "Güterwagen",
            }));
        }
        assert!(first.contains("124\u{a0}mm"));
        assert!(!second.contains("124\u{a0}mm"));
        assert_eq!(second.matches(&format!("<dd>{missing}</dd>")).count(), 6);
    }
}
