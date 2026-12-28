// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Image loading, stopped inspections and cleanup on either engine.

mod replacement;

use std::cell::RefCell;

use crate::CheckResult;
use crate::offline::{Case, Engine, TrialImage, finish, install_pair, staging};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Event {
    Verify,
    CheckTag(&'static str),
    Load(Engine, &'static str),
    Unload(&'static str),
    Provider,
    Prepare(&'static str),
    Start(&'static str),
    Remove(&'static str),
}

#[derive(Clone, Copy)]
struct Containers {
    gallery: &'static str,
    limits: &'static str,
    cpu: &'static str,
}

const REPLACEMENTS: Containers = Containers {
    gallery: "new-gallery",
    limits: "new-worker",
    cpu: "new-cpu",
};

struct Probe<'a> {
    replacement: Containers,
    id: &'static str,
    trace: &'a RefCell<Vec<Event>>,
    failure: Option<Event>,
}

impl Probe<'_> {
    fn container(&self, case: Case) -> &'static str {
        if self.trace.borrow().contains(&Event::Unload(GALLERY)) {
            return match case {
                Case::Gallery => self.replacement.gallery,
                Case::Limits => self.replacement.limits,
                Case::Cpu => self.replacement.cpu,
            };
        }
        match case {
            Case::Cpu => CPU,
            Case::Limits | Case::Gallery => self.id,
        }
    }

    fn record(&self, event: Event) -> CheckResult {
        self.trace.borrow_mut().push(event);
        if self.failure == Some(event) {
            return Err("simulated installation failure".into());
        }
        Ok(())
    }
}

impl TrialImage for Probe<'_> {
    fn require_free_tag(&self, _: Engine) -> CheckResult {
        self.record(Event::CheckTag(self.id))
    }

    fn with_loaded(&self, engine: Engine, next: impl FnOnce() -> CheckResult) -> CheckResult {
        self.record(Event::Load(engine, self.id))?;
        finish(next(), self.record(Event::Unload(self.id)))
    }

    fn with_stopped(
        &self,
        _: Engine,
        case: Case,
        next: impl FnOnce(&str) -> CheckResult,
    ) -> CheckResult {
        let id = self.container(case);
        let result = self.record(Event::Prepare(id)).and_then(|()| next(id));
        finish(result, self.record(Event::Remove(id)))
    }

    fn start(&self, _: Engine, case: Case, id: &str) -> CheckResult {
        let expected = self.container(case);
        assert_eq!(id, expected);
        self.record(Event::Start(expected))
    }
}

const SIGNED: &[u8] = b"original";
const VERIFIED: [Option<&[u8]>; 2] = [Some(SIGNED); 2];

fn rehearse(
    engine: Engine,
    ids: [&'static str; 2],
    readings: [Option<&[u8]>; 2],
    failure: Option<Event>,
) -> (CheckResult, Vec<Event>) {
    let [first, second] = readings;
    replace(
        engine,
        ids,
        REPLACEMENTS,
        [first, second, Some(SIGNED), Some(SIGNED)],
        failure,
    )
}

fn replace(
    engine: Engine,
    ids: [&'static str; 2],
    replacement: Containers,
    readings: [Option<&[u8]>; 4],
    failure: Option<Event>,
) -> (CheckResult, Vec<Event>) {
    let events = RefCell::new(Vec::new());
    let pair = ids.map(|id| Probe {
        replacement,
        id,
        trace: &events,
        failure,
    });
    let mut listings = readings.into_iter();
    let result = install_pair(
        engine,
        &pair,
        SIGNED,
        &crate::offline::compose::configuration::fixtures(),
        |seen| {
            let ids = [
                GALLERY,
                WORKER,
                CPU,
                replacement.gallery,
                replacement.limits,
                replacement.cpu,
            ];
            assert_eq!(seen.len(), ids.len());
            assert!(ids.iter().all(|id| seen.contains(*id)));
            events.borrow_mut().push(Event::Provider);
            Ok(())
        },
        || {
            events.borrow_mut().push(Event::Verify);
            let listing = listings.next().expect("at most one check per load");
            Ok(listing.ok_or("simulated inventory read error")?.to_vec())
        },
    );
    (result, events.into_inner())
}

const GALLERY: &str = "gallery";
const WORKER: &str = "worker";
const CPU: &str = "cpu";
const ROLES: [&str; 2] = [GALLERY, WORKER];

#[test]
fn missing_configuration_stops_each_load_and_unwinds_the_gallery() -> CheckResult {
    use std::fs;

    let directory = staging::scratch("compose-load")?.canonicalize()?;
    let path = directory.join("compose.i0.json");
    for engine in [Engine::Docker, Engine::Podman] {
        for (missing, missing_at) in ROLES.into_iter().chain(ROLES).enumerate() {
            let trace = RefCell::new(Vec::new());
            let pair = ROLES.map(|id| Probe {
                replacement: REPLACEMENTS,
                id,
                trace: &trace,
                failure: None,
            });
            fs::write(&path, include_bytes!("../../../fixtures/compose.i0.json"))?;
            let mut checks = 0;
            let result = install_pair(
                engine,
                &pair,
                SIGNED,
                &directory,
                |_| Ok(()),
                || {
                    trace.borrow_mut().push(Event::Verify);
                    if checks == missing {
                        fs::remove_file(&path)?;
                    }
                    checks += 1;
                    Ok(SIGNED.to_vec())
                },
            );
            let events = trace.into_inner();
            assert!(
                result.is_err(),
                "{engine:?} loaded {missing_at} without configuration"
            );
            let (events, gallery) = if missing < ROLES.len() {
                (events.as_slice(), GALLERY)
            } else {
                (
                    replacement::after_first(engine, &events),
                    REPLACEMENTS.gallery,
                )
            };
            assert!(!events.contains(&Event::Load(engine, missing_at)));
            assert!(!events.iter().any(|event| matches!(event, Event::Start(_))));
            if missing_at == WORKER {
                assert!(events.contains(&Event::Load(engine, GALLERY)));
                assert!(events.ends_with(&[Event::Remove(gallery), Event::Unload(GALLERY)]));
            }
        }
    }
    fs::remove_dir(directory)?;
    Ok(())
}

#[test]
fn occupied_worker_tag_prevents_loading_the_gallery() {
    use Event::CheckTag;

    let (result, events) = rehearse(Engine::Docker, ROLES, VERIFIED, Some(CheckTag(WORKER)));
    assert!(result.is_err());
    assert_eq!(events, [CheckTag(GALLERY), CheckTag(WORKER)]);
}

#[test]
fn a_failed_inventory_check_blocks_the_affected_load() {
    use Event::{CheckTag, Load, Prepare, Remove, Verify};

    for engine in [Engine::Docker, Engine::Podman] {
        for invalid in [None, Some(b"modified".as_slice())] {
            let (result, events) = rehearse(engine, ROLES, [invalid, Some(SIGNED)], None);
            assert!(result.is_err());
            assert_eq!(events, [CheckTag(GALLERY), CheckTag(WORKER), Verify]);

            let (result, events) = rehearse(engine, ROLES, [Some(SIGNED), invalid], None);
            assert!(result.is_err());
            assert_eq!(
                events,
                [
                    CheckTag(GALLERY),
                    CheckTag(WORKER),
                    Verify,
                    CheckTag(GALLERY),
                    Load(engine, GALLERY),
                    Prepare(GALLERY),
                    Verify,
                    Remove(GALLERY),
                    Event::Unload(GALLERY),
                ]
            );
        }
    }
}

#[test]
fn failed_load_prevents_start_and_removes_any_prepared_gallery() {
    use Event::{Load, Remove, Start};

    for engine in [Engine::Docker, Engine::Podman] {
        for role in ROLES {
            let failure = Load(engine, role);
            let (result, events) = rehearse(engine, ROLES, VERIFIED, Some(failure));
            assert!(result.is_err());
            assert!(!events.iter().any(|event| matches!(event, Start(_))));
            if role == GALLERY {
                assert_eq!(events.last(), Some(&failure));
            } else {
                assert!(events.ends_with(&[failure, Remove(GALLERY), Event::Unload(GALLERY)]));
            }
        }
    }
}

#[test]
fn refuses_a_bad_second_preflight_or_duplicate_id_before_either_start() {
    use Event::{Prepare, Remove, Start};

    for (ids, failure) in [
        (ROLES, Some(Prepare(WORKER))),
        (ROLES, Some(Prepare(CPU))),
        ([GALLERY; 2], None),
        ([GALLERY, CPU], None),
        ([CPU, WORKER], None),
    ] {
        let (result, events) = rehearse(Engine::Docker, ids, VERIFIED, failure);
        assert!(result.is_err());
        assert!(!events.iter().any(|event| matches!(event, Start(_))));
        assert!(events.ends_with(&[
            Remove(ids[1]),
            Event::Unload(ids[1]),
            Remove(ids[0]),
            Event::Unload(ids[0])
        ]));
    }
}

#[test]
fn reports_start_and_removal_failures_and_attempts_both_cleanups() {
    use Event::{Remove, Start};

    for failure in [
        Start(GALLERY),
        Start(CPU),
        Start(WORKER),
        Remove(CPU),
        Remove(WORKER),
        Remove(GALLERY),
        Event::Unload(GALLERY),
        Event::Unload(WORKER),
    ] {
        let (result, events) = rehearse(Engine::Docker, ROLES, VERIFIED, Some(failure));
        assert!(result.is_err());
        if failure == Start(GALLERY) {
            assert!(!events.contains(&Start(CPU)));
        }
        if matches!(failure, Start(GALLERY | CPU)) {
            assert!(!events.contains(&Start(WORKER)));
        }
        assert!(events.ends_with(&[
            Remove(CPU),
            Remove(WORKER),
            Event::Unload(WORKER),
            Remove(GALLERY),
            Event::Unload(GALLERY)
        ]));
        assert_eq!(events.iter().filter(|e| **e == Event::Verify).count(), 2);
    }
}
