// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Replacement after a complete installation and removal on the same engine.

use super::{CPU, Containers, Event, GALLERY, REPLACEMENTS, ROLES, SIGNED, VERIFIED, WORKER};
use crate::offline::Engine;

fn cycle(engine: Engine, ids: Containers) -> Vec<Event> {
    use Event::{CheckTag, Load, Prepare, Remove, Start, Unload, Verify};

    vec![
        CheckTag(GALLERY),
        CheckTag(WORKER),
        Verify,
        CheckTag(GALLERY),
        Load(engine, GALLERY),
        Prepare(ids.gallery),
        Verify,
        CheckTag(WORKER),
        Load(engine, WORKER),
        Prepare(ids.limits),
        Prepare(ids.cpu),
        Start(ids.gallery),
        Start(ids.cpu),
        Start(ids.limits),
        Remove(ids.cpu),
        Remove(ids.limits),
        Unload(WORKER),
        Remove(ids.gallery),
        Unload(GALLERY),
    ]
}

const ORIGINAL: Containers = Containers {
    gallery: GALLERY,
    limits: WORKER,
    cpu: CPU,
};

#[test]
fn reloads_both_archives_after_cleanup_and_runs_the_provider_once() {
    for engine in [Engine::Docker, Engine::Podman] {
        let (result, events) = super::rehearse(engine, ROLES, VERIFIED, None);
        result.expect("valid installation");
        let mut expected = cycle(engine, ORIGINAL);
        let mut second = cycle(engine, REPLACEMENTS);
        let unload = second
            .iter()
            .position(|event| *event == Event::Unload(WORKER))
            .expect("worker unload");
        second.insert(unload, Event::Provider);
        expected.extend(second);
        assert_eq!(events, expected);
    }
}

pub(super) fn after_first(engine: Engine, events: &[Event]) -> &[Event] {
    events
        .strip_prefix(cycle(engine, ORIGINAL).as_slice())
        .expect("first installation")
}

#[test]
fn rejects_each_retired_id_in_any_replacement_role_before_start() {
    for retired in [GALLERY, WORKER, CPU] {
        for next in [
            Containers {
                gallery: retired,
                ..REPLACEMENTS
            },
            Containers {
                limits: retired,
                ..REPLACEMENTS
            },
            Containers {
                cpu: retired,
                ..REPLACEMENTS
            },
        ] {
            let engine = Engine::Podman;
            let (result, events) = super::replace(engine, ROLES, next, [Some(SIGNED); 4], None);
            assert!(result.is_err(), "reused {retired}");
            let second = after_first(engine, &events);
            assert!(second.contains(&Event::Prepare(retired)));
            assert!(
                !second
                    .iter()
                    .any(|e| matches!(e, Event::Start(_) | Event::Provider))
            );
            assert_eq!(second.last(), Some(&Event::Unload(GALLERY)));
        }
    }
}

#[test]
fn failed_reverification_stops_replacement_before_the_affected_load() {
    for (index, role) in [(2, GALLERY), (3, WORKER)] {
        for invalid in [None, Some(b"modified".as_slice())] {
            let mut readings = [Some(SIGNED); 4];
            readings[index] = invalid;
            let engine = Engine::Docker;
            let (result, events) = super::replace(engine, ROLES, REPLACEMENTS, readings, None);
            assert!(result.is_err());
            let second = after_first(engine, &events);
            assert!(!second.contains(&Event::Load(engine, role)));
            assert!(
                !second
                    .iter()
                    .any(|e| matches!(e, Event::Start(_) | Event::Provider))
            );
        }
    }
}

#[test]
fn a_failed_replacement_never_runs_the_provider() {
    for id in [REPLACEMENTS.gallery, REPLACEMENTS.cpu, REPLACEMENTS.limits] {
        let engine = Engine::Docker;
        let failure = Event::Start(id);
        let (result, events) = super::rehearse(engine, ROLES, VERIFIED, Some(failure));
        assert!(result.is_err());
        let second = after_first(engine, &events);
        assert!(second.contains(&failure));
        assert!(!second.contains(&Event::Provider));
        assert!(second.ends_with(&[
            Event::Remove(REPLACEMENTS.cpu),
            Event::Remove(REPLACEMENTS.limits),
            Event::Unload(WORKER),
            Event::Remove(REPLACEMENTS.gallery),
            Event::Unload(GALLERY),
        ]));
    }
}
