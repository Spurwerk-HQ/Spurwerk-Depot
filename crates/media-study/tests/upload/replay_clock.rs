// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Replay observations before and after the original deadline.

use core::time::Duration;

use spwk_depot_media_study::api::{
    PieceEnd, UploadAccess, UploadAction, UploadDecision, UploadMaxAge, UploadPost, UploadReplay,
};

use super::replay_fixture as fixture;
use super::replay_fixture::RESOURCE;

#[test]
fn the_clock_cannot_reverse_while_fetching_a_receipt() {
    let request = fixture::post();
    let (_, mut entry) = fixture::first(request);
    let mut ages = [Duration::from_secs(3), Duration::from_secs(2)].into_iter();
    let current = || UploadAccess {
        age: ages.next().unwrap(),
        ..super::access()
    };
    assert_eq!(
        request.replay(current, |_| Some(&entry)),
        UploadReplay::Denied
    );
    for denied in super::denied_access() {
        assert_eq!(
            entry.apply(denied, UploadAction::Offset, |_| panic!("denied")),
            UploadDecision::Denied
        );
    }
    assert_eq!(
        entry.apply(super::access(), UploadAction::Offset, |_| panic!(
            "verified"
        )),
        UploadDecision::Closed
    );
}

#[test]
fn replay_distinguishes_earlier_observations_from_closed_resources() {
    let request = UploadPost {
        bytes: b"",
        end: PieceEnd::More,
        ..fixture::post()
    };
    let deadline = Duration::from_hours(24);
    let at = || UploadAccess {
        age: deadline,
        ..super::access()
    };
    for (age, action, decision, replay) in [
        (
            Duration::from_secs(1),
            UploadAction::Cancel,
            UploadDecision::Cancelled,
            UploadReplay::Reconcile,
        ),
        (
            deadline,
            UploadAction::Offset,
            UploadDecision::Expired,
            UploadReplay::Expired,
        ),
    ] {
        let (_, mut record) = fixture::first(request);
        let later = UploadAccess {
            age,
            ..super::access()
        };
        assert_eq!(
            record.apply(later, action, |_| panic!("inspection")),
            decision
        );
        assert_eq!(fixture::retry(request, &record), UploadReplay::Denied);
        assert_eq!(request.replay(at, |_| Some(&record)), replay);
    }
}

#[test]
fn a_retry_cannot_renew_or_revive_an_upload() {
    let request = UploadPost {
        bytes: b"",
        end: PieceEnd::More,
        ..fixture::post()
    };
    let (_, mut entry) = fixture::first(request);
    let deadline = Duration::from_hours(24);
    let before = || UploadAccess {
        age: deadline.checked_sub(Duration::from_nanos(1)).unwrap(),
        ..super::access()
    };
    let at = || UploadAccess {
        age: deadline,
        ..super::access()
    };
    assert_eq!(
        request.replay(before, |_| Some(&entry)),
        UploadReplay::Pending(RESOURCE, UploadMaxAge::remaining(before().age).unwrap())
    );
    assert_eq!(request.replay(at, |_| Some(&entry)), UploadReplay::Expired);
    assert_eq!(
        entry.apply(at(), UploadAction::Offset, |_| panic!("expired")),
        UploadDecision::Expired
    );
    let (_, mut cancelled) = fixture::first(request);
    assert_eq!(
        cancelled.apply(super::access(), UploadAction::Cancel, |_| panic!("cancel")),
        UploadDecision::Cancelled
    );
    assert_eq!(fixture::retry(request, &cancelled), UploadReplay::Reconcile);
    assert_eq!(
        request.replay(at, |_| Some(&cancelled)),
        UploadReplay::Reconcile
    );
    let (_, stored) = fixture::first(fixture::post());
    assert_eq!(
        fixture::post().replay(at, |_| Some(&stored)),
        UploadReplay::Reconcile
    );
}
