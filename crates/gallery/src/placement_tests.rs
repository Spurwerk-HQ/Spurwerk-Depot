// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Script-free placement decisions for the synthetic wagon.

use crate::catalogue::Language;
use crate::page::Page;
use crate::view;

fn main(language: Language, suffix: &str) -> String {
    let name = format!("{}-{suffix}.html", language.tag());
    let html = view::render(Page::named(&name).expect("known route")).unwrap();
    assert!(!html.contains("<script"));
    let (_, body) = html.split_once("<main ").unwrap();
    body.replace(['\u{2068}', '\u{2069}'], "")
}

#[test]
fn box_entry_only_opens_the_matching_wagons_position_check() {
    for language in Language::ALL {
        let tag = language.tag();
        for (prefix, number) in [("", "H0-003"), ("004-", "H0-004")] {
            let page = main(language, &format!("{prefix}locate"));
            assert!(page.contains(number));
            assert!(page.contains(r#"pattern="H0-017|04270361589204617385""#));
            assert!(page.contains(r#"for="box""#));
            assert!(page.contains(r#"aria-describedby="hint""#));
            assert!(page.contains("required"));
            assert!(page.contains(&format!(r#"action="{tag}-{prefix}place.html#check""#)));
            let destination = format!("{tag}-{prefix}wagon.html#place");
            let cancel =
                format!(r#"<nav aria-labelledby="cancel"><a id="cancel" href="{destination}">"#);
            assert!(
                page.contains(&cancel),
                "unnamed cancellation for {tag} {number}"
            );
            for absent in [" name=", "scan-panel", "placed.html", "move.html", "://"] {
                assert!(!page.contains(absent), "{absent}");
            }
        }
    }
}

#[test]
fn the_wagon_links_to_the_trial_and_only_a_short_position_requires_an_override() {
    for language in Language::ALL {
        let tag = language.tag();
        let wagon = main(language, "wagon");
        assert!(wagon.contains(&format!(r#"id="place" href="{tag}-locate.html#box""#)));
        for suffix in ["place", "place-short", "place-unknown", "place-occupied"] {
            let page = main(language, suffix);
            for item in ["H0-003", "H0-017", "04", "124 mm"] {
                assert!(page.contains(item));
            }
            assert!(page.contains(&format!(r#"href="{tag}-wagon.html#place""#)));
            for field in page.split("<input").skip(1) {
                let (attributes, _) = field.split_once('>').unwrap();
                assert!(!attributes.contains(" checked"));
            }
            assert!(!page.contains("-move.html"));
            assert_eq!(
                page.contains(r#"type="checkbox" required"#),
                suffix == "place-short"
            );
            let action = format!(r#"action="{tag}-placed.html#placed""#);
            assert_eq!(page.contains(&action), suffix != "place-occupied");
            if suffix == "place-occupied" {
                assert!(!page.contains("<form"));
            }
            if suffix == "place-short" {
                assert!(page.contains("120 mm"));
                let required = match language {
                    Language::English => "(required)",
                    Language::German => "(erforderlich)",
                };
                assert!(page.contains(&format!("{required}</label>")));
            }
            if suffix == "place-unknown" {
                assert!(page.contains(match language {
                    Language::English => "Unknown",
                    Language::German => "Unbekannt",
                }));
                assert!(!page.contains("<dd>0 mm</dd>"));
            }
        }
    }
}

#[test]
fn recorded_location_links_to_undo_and_a_separate_conflict() {
    for language in Language::ALL {
        let tag = language.tag();
        let page = main(language, "placed");
        for item in ["H0-003", "H0-017", "04", r#"id="placed" tabindex="-1""#] {
            assert!(page.contains(item));
        }
        assert!(page.contains(&format!(r#"href="{tag}-wagon.html#place""#)));
        assert!(page.contains(&format!(r#"href="{tag}-move.html#comparison""#)));
        assert!(!page.contains("-result.html"));
    }
}

#[test]
fn the_unmeasured_wagon_keeps_its_number_through_review_and_language_changes() {
    for language in Language::ALL {
        let tag = language.tag();
        for suffix in [
            "wagon",
            "locate",
            "place",
            "place-short",
            "place-occupied",
            "place-unknown",
            "placed",
            "move",
            "move-layout",
            "move-workshop",
            "move-layout-result",
            "move-workshop-result",
        ] {
            let name = format!("{tag}-004-{suffix}.html");
            let html = view::render(Page::named(&name).expect("second example route"))
                .expect("localised page");
            assert!(html.contains("H0-004"), "{name}");
            assert!(!html.contains("H0-003"), "{name}");
            for choice in Language::ALL {
                let other = format!(r#"href="{}-004-{suffix}.html""#, choice.tag());
                assert!(html.contains(&other), "wrong language target on {name}");
            }
            if suffix == "wagon" {
                assert!(html.contains(&format!(r#"href="{tag}-results.html#row-H0-004""#)));
            }
            if matches!(suffix, "place" | "place-short" | "place-unknown") {
                assert!(html.contains(match language {
                    Language::English => "The wagon length has not been measured.",
                    Language::German => "Die Wagenlänge wurde noch nicht gemessen.",
                }));
                assert!(!html.contains("Too short") && !html.contains("Zu kurz"));
            }
            if suffix.starts_with("place-") || suffix == "place" {
                assert!(!html.contains(r#"type="checkbox""#));
                assert_eq!(
                    html.contains(&format!(r#"action="{tag}-004-placed.html#placed""#)),
                    suffix != "place-occupied"
                );
            }
        }
    }
}

#[test]
fn the_compartment_boundary_is_exact_and_occupancy_takes_priority() {
    use spwk_depot_equipment::api::{Length, Measurement, Source, StorageFit};

    use crate::page::PositionTrial;
    use crate::placement::Assessment;

    let measured = |amount| Measurement::Known {
        length: Length::from_micrometres(amount).expect("positive length"),
        source: Source::Measured,
    };
    let assess = |slot, wagon| Assessment::new(slot, wagon).expect("slot").fit;
    let vacant = PositionTrial::Vacant;
    assert_eq!(assess(vacant, measured(130_000)), StorageFit::Fits);
    assert!(matches!(
        assess(vacant, measured(130_001)),
        StorageFit::Overlength { .. }
    ));
    assert_eq!(assess(vacant, Measurement::Unknown), StorageFit::Unknown);
    for wagon in [measured(130_000), measured(130_001), Measurement::Unknown] {
        assert_eq!(assess(PositionTrial::Occupied, wagon), StorageFit::Occupied);
    }
}
