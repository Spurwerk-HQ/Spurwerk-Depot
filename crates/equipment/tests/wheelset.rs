// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T03 electrical evidence on a synthetic wagon with mixed wheelsets.

use spwk_depot_equipment::api::{
    AxlePath, DetectionEvidence, DetectionMethod, DetectionTest, Milliohms, Observation, Wheelset,
};

const SECTION: &str = "test section A, low sensitivity";

#[test]
fn an_electrical_path_or_reading_alone_never_confirms_detection() {
    let wagon = [
        Wheelset {
            path: AxlePath::Bridge,
            measured: Some(Milliohms(0)),
            tests: &[],
        },
        Wheelset {
            path: AxlePath::Resistor,
            measured: Some(Milliohms(15_000_125)),
            tests: &[],
        },
        Wheelset {
            path: AxlePath::Insulated,
            ..Wheelset::default()
        },
        Wheelset::default(),
    ];
    let [bridge, resistor, insulated, unknown] = wagon;
    assert_ne!(bridge.path, resistor.path);
    assert_ne!(insulated.path, unknown.path);
    assert_eq!(bridge.measured, Some(Milliohms(0)));
    assert_eq!(resistor.measured, Some(Milliohms(15_000_125)));
    assert_eq!(unknown.measured, None);
    for wheelset in wagon {
        for method in [DetectionMethod::Current, DetectionMethod::Contact] {
            assert_eq!(
                wheelset.evidence(method, SECTION),
                DetectionEvidence::Unknown
            );
        }
    }
}

#[test]
fn tests_only_apply_to_the_recorded_method_and_conditions() {
    let tests = [
        DetectionTest::new(DetectionMethod::Current, SECTION, Observation::NotDetected).unwrap(),
        DetectionTest::new(DetectionMethod::Current, "section B", Observation::Detected).unwrap(),
        DetectionTest::new(DetectionMethod::Contact, SECTION, Observation::Detected).unwrap(),
    ];
    let wheelset = Wheelset {
        path: AxlePath::Resistor,
        measured: None,
        tests: &tests,
    };
    assert_eq!(
        wheelset.evidence(DetectionMethod::Current, SECTION),
        DetectionEvidence::NotDetected
    );
    assert_eq!(
        wheelset.evidence(DetectionMethod::Contact, SECTION),
        DetectionEvidence::Detected
    );
    assert_eq!(
        wheelset.evidence(DetectionMethod::Current, "section B"),
        DetectionEvidence::Detected
    );
    assert_eq!(
        wheelset.evidence(DetectionMethod::Contact, "section B"),
        DetectionEvidence::Unknown
    );
}

#[test]
fn repeated_reports_preserve_the_readings_and_their_exact_conditions() {
    let method = DetectionMethod::Contact;
    let conditions = "section B, setting 2";
    for (observation, expected) in [
        (Observation::Detected, DetectionEvidence::Detected),
        (Observation::NotDetected, DetectionEvidence::NotDetected),
    ] {
        let trial = DetectionTest::new(method, conditions, observation).unwrap();
        let tests = [trial, trial];
        let wheelset = Wheelset {
            tests: &tests,
            ..Wheelset::default()
        };
        assert_eq!(trial.conditions(), conditions);
        assert_eq!(trial.method(), method);
        assert_eq!(trial.observation(), observation);
        assert_eq!(wheelset.evidence(method, conditions), expected);
        assert_eq!(
            wheelset.evidence(method, "section B"),
            DetectionEvidence::Unknown
        );
        assert_eq!(wheelset.path, AxlePath::Unknown);
    }
}

#[test]
fn repeated_observations_keep_conflicts_in_both_orders() {
    let method = DetectionMethod::Current;
    let yes = DetectionTest::new(method, SECTION, Observation::Detected).unwrap();
    let no = DetectionTest::new(method, SECTION, Observation::NotDetected).unwrap();
    for tests in [[yes, no, yes], [no, yes, no], [no, no, yes], [yes, yes, no]] {
        let wheelset = Wheelset {
            tests: &tests,
            ..Wheelset::default()
        };
        assert_eq!(
            wheelset.evidence(method, SECTION),
            DetectionEvidence::Contradictory
        );
    }
    assert!(DetectionTest::new(method, "  ", Observation::Detected).is_none());
}
