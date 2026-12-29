// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Connected synthetic wagon creation, storage and conflict handling.

use crate::catalogue::Language;
use crate::page::{Destination, MovementReview};
use crate::rehearsal::{Stage, Trial};

#[test]
fn overlength_requires_a_deliberate_choice_and_replays_cannot_move_stock() {
    for language in Language::ALL {
        let mut trial = Trial::new(language);
        assert!(trial.submit("place", "").is_err());
        trial.submit("freight", "007-B").expect("minimal article");
        let length = match language {
            Language::English => "130.001 mm",
            Language::German => "130,001 mm",
        };
        trial.submit("locate", length).expect("one micrometre over");
        trial.submit("find", "H0-018").expect("correctable box");
        assert_eq!(trial.stage(), Stage::Locate);
        assert!(trial.submit("accept", "").is_err());
        trial.submit("find", "H0-017").expect("trial box");
        assert_eq!(trial.stage(), Stage::Review);
        assert!(trial.submit("place", "").is_err());
        assert_eq!(trial.stage(), Stage::Review);
        trial.submit("accept", "").expect("overlength accepted");
        assert!(trial.submit("accept", "").is_err());
        assert_eq!(trial.stage(), Stage::Placed);
        trial.submit("undo", "").expect("unplace");
        assert_eq!(trial.stage(), Stage::Measure);
        assert_eq!(trial.length(), length);
    }
}

#[test]
fn creation_and_correction_never_discard_the_original_input() {
    for language in Language::ALL {
        let mut trial = Trial::new(language);
        trial.submit("coach", "  ").expect("correctable name");
        assert_eq!(trial.stage(), Stage::Create);
        trial.submit("coach", "007 <&> \"A\"").expect("name");
        trial.submit("locate", "1/3 in").expect("no rounding");
        assert_eq!(trial.stage(), Stage::Measure);
        assert_eq!(trial.length(), "1/3 in");
        trial
            .submit("locate", "3/4 in")
            .expect("exact inch fraction");
        trial.submit("back", "H0-01").expect("return from search");
        assert_eq!(trial.length(), "3/4 in");
        trial.submit("edit", "5/8 in").expect("return to name");
        assert_eq!(trial.stage(), Stage::Create);
        assert!(
            trial
                .html()
                .expect("form")
                .contains("007 &lt;&amp;&gt; &quot;A&quot;")
        );
        trial.submit("freight", "007-B").expect("changed article");
        assert_eq!(trial.length(), "5/8 in");
        trial.submit("locate", "130").expect("exact fit");
        assert!(trial.html().expect("form").contains("H0-01"));
        trial
            .submit("find", "04270361589204617385")
            .expect("keyboard reader");
        trial.submit("cancel", "").expect("cancel the review");
        assert_eq!(trial.stage(), Stage::Locate);
        trial.submit("find", "H0-017").expect("short number");
        trial
            .submit("place", "")
            .expect("exact fit needs no override");
        assert_eq!(trial.stage(), Stage::Placed);
    }
}

#[test]
fn both_conflict_paths_require_review_and_preserve_the_new_individual() {
    for choice in Destination::ALL {
        let mut trial = Trial::new(Language::English);
        for (command, value) in [("coach", "006"), ("locate", ""), ("find", "H0-017")] {
            trial.submit(command, value).expect("valid step");
        }
        let review = trial.html().expect("review");
        assert!(review.contains("Fit unknown"));
        assert!(!review.contains("checkbox"));
        trial.submit("place", "").expect("unknown is allowed");
        trial.submit("conflict", "").expect("concurrent edit");
        assert!(trial.submit("confirm", "").is_err());
        trial.submit(choice.slug(), "").expect("review");
        trial.submit("cancel", "").expect("keep both changes");
        assert_eq!(trial.stage(), Stage::Conflict(MovementReview::Pending));
        trial.submit(choice.slug(), "").expect("review again");
        trial.submit("confirm", "").expect("confirm");
        assert_eq!(
            trial.stage(),
            Stage::Conflict(MovementReview::Result(choice))
        );
        let result = trial.html().expect("result");
        for expected in ["H0-005", "006", "Passenger coach"] {
            assert!(result.contains(expected), "{expected}");
        }
        assert!(!result.contains("H0-003"));
        assert!(trial.submit("confirm", "").is_err());
    }
}

#[test]
fn a_mixed_direction_wagon_name_is_isolated_from_its_number_and_category() {
    for language in Language::ALL {
        let mut trial = Trial::new(language);
        let form = trial.html().expect("new wagon");
        assert!(form.contains(r#"id="designation" dir="auto""#));
        trial.submit("coach", "عربة 007 & B").expect("article");
        let summary = trial.html().expect("measurement stage");
        assert!(summary.contains("<bdi>عربة 007 &amp; B</bdi>"));
    }
}

#[test]
fn language_changes_preserve_the_draft_and_never_reinterpret_bad_separators() {
    let mut trial = Trial::new(Language::English);
    trial
        .submit("switch-coach", "001-A")
        .expect("switch to German");
    let page = trial.html().expect("German name");
    assert!(page.contains(r#"value="coach" checked"#));
    assert!(page.contains("001-A"));
    trial.submit("coach", "001-A").expect("designation");
    trial.submit("switch", "1.2 mm").expect("invalid German");
    let page = trial.html().expect("correction");
    assert!(page.contains(r#"lang="de-DE""#));
    assert!(page.contains(r#"aria-invalid="true""#));
    trial
        .submit("switch", "1,250 mm")
        .expect("switch to English");
    assert_eq!(trial.length(), "1.250 mm");
    trial.submit("more", "1.250 mm").expect("step");
    assert_eq!(trial.length(), "1.35");
    trial.submit("locate", "1.35").expect("box lookup");
    trial.submit("switch", "H0-01").expect("switch to German");
    assert_eq!(trial.length(), "1,35");
    assert!(trial.html().expect("German lookup").contains("H0-01"));
}

#[test]
fn session_rejects_malformed_frames_and_has_a_finite_lifetime() {
    use crate::rehearsal::run;

    let mut inputs = vec![
        b"coach\0".to_vec(),
        b"coach\0name".to_vec(),
        b"coach\0A\nB\0".to_vec(),
        b"switch\0\xff\0".to_vec(),
        vec![b'X'; 33],
        b"switch\0\0".repeat(65),
    ];
    inputs.push(format!("coach\0{}\0", "a".repeat(257)).into_bytes());
    for bytes in inputs {
        assert!(run(Language::English, bytes.as_slice(), std::io::sink()).is_err());
    }
    let mut output = Vec::new();
    run(
        Language::English,
        &b"coach\0one\0locate\0\0find\0H0-017\0place\0\0"[..],
        &mut output,
    )
    .expect("one placement");
    let pages = String::from_utf8(output).expect("HTML pages");
    assert!(pages.ends_with('\0'));
    let mut replies = pages.split_terminator('\0');
    for title in [
        "Add a wagon",
        "Check a wagon measurement",
        "Find a box",
        "Check the storage position",
        "Wagon placed in storage",
    ] {
        assert!(
            replies
                .next()
                .expect("next page")
                .contains(&format!("<title>{title}</title>"))
        );
    }
    assert_eq!(replies.next(), None);
}

#[test]
fn a_field_pair_must_end_at_the_second_delimiter() {
    use crate::fields;

    let mut stream = &b"coach\0B\0next\0\0"[..];
    let (action, name) = fields::pair(&mut stream).expect("one pair");
    assert_eq!(action, "coach");
    assert_eq!(name, "B");
    assert_eq!(stream, b"next\0\0");
    for mut bytes in [
        b"find\0".as_slice(),
        b"find\0H0",
        b"find\0H0\t017\0",
        b"find\0\xff\0",
    ] {
        assert!(fields::pair(&mut bytes).is_err());
    }
    let full = format!("{}\0{}\0", "a".repeat(32), "ü".repeat(128));
    assert!(fields::pair(&mut full.as_bytes()).is_ok());
    let oversize = format!("{}\0{}\0", "a".repeat(32), "ü".repeat(129));
    assert!(fields::pair(&mut oversize.as_bytes()).is_err());
}

#[test]
fn switching_with_an_invalid_length_never_bypasses_the_article_fields() {
    for command in ["switch", "switch-coach", "switch-freight"] {
        let mut trial = Trial::new(Language::English);
        trial.submit("coach", "Demo").expect("article");
        trial.submit("edit", "1/3 in").expect("edit draft");
        trial.submit(command, "  ").expect("language control");
        assert_eq!(trial.stage(), Stage::Create);
        assert!(
            trial
                .html()
                .expect("article fields")
                .contains("designation")
        );
        assert!(trial.submit("locate", "").is_err());
        trial.submit("coach", "Demo").expect("valid article");
        assert_eq!(trial.stage(), Stage::Measure);
        assert_eq!(trial.length(), "1/3 in");
        assert!(
            trial
                .html()
                .expect("correction")
                .contains(r#"aria-invalid="true""#)
        );
    }
}

#[test]
fn rejected_entries_focus_the_field_with_the_linked_correction() {
    for language in Language::ALL {
        let mut trial = Trial::new(language);
        assert!(!trial.html().expect("initial form").contains("autofocus"));
        for (command, value, target) in [
            ("switch", "", "stage"),
            ("switch", "Draft", "stage"),
            ("coach", "  ", "designation"),
            ("coach", "Demo", "stage"),
            ("locate", "1/3 in", "length"),
            ("edit", "1/3 in", "stage"),
            ("switch-coach", "Demo", "stage"),
            ("coach", "Demo", "length"),
            ("locate", "130", "stage"),
            ("find", "H0-018", "box"),
            ("find", "H0-017", "stage"),
        ] {
            trial.submit(command, value).expect("permitted action");
            let page = trial.html().expect("response");
            assert_eq!(page.matches(" autofocus").count(), 1, "{command}");
            let focused = page
                .split('<')
                .find_map(|element| {
                    let (tag, _) = element.split_once('>')?;
                    tag.contains(" autofocus").then_some(tag)
                })
                .expect("one focused element");
            assert!(focused.contains(&format!(r#"id="{target}""#)), "{focused}");
            if target != "stage" {
                assert!(focused.contains(r#"aria-invalid="true""#));
            }
            if page.contains(r#"id="result""#) {
                assert!(focused.contains("aria-describedby=") && focused.contains("result"));
            }
        }
    }
}

#[test]
fn rehearsal_actions_stay_in_responsive_groups_and_keep_their_descriptions() {
    let mut trial = Trial::new(Language::English);
    for (command, value, expected) in [
        ("coach", "Demo", r#"value="create""#),
        ("locate", "131", r#"value="locate""#),
        ("find", "H0-017", r#"value="back" formnovalidate"#),
        ("accept", "", r#"value="place" aria-describedby="decision""#),
        ("conflict", "", r#"value="undo""#),
        ("workshop", "", r#"value="workshop""#),
        (
            "confirm",
            "",
            r#"value="confirm" aria-describedby="effect""#,
        ),
    ] {
        let html = trial.html().expect("trial stage");
        let (_, form) = html.split_once("<form ").expect("trial form");
        let (attributes, _) = form.split_once('>').expect("form attributes");
        assert!(attributes.contains(r#"class="movement""#));
        let (before, _) = form.split_once(expected).expect("named action");
        let (_, row) = before
            .rsplit_once(r#"<div class="tools">"#)
            .expect("action group");
        assert!(
            !row.contains("</div>"),
            "{command} is outside the responsive group"
        );
        trial.submit(command, value).expect("valid transition");
    }
}
