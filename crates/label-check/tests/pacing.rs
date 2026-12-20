// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Camera preview and recognition run at independent rates.

use std::time::Duration;

use spwk_depot_label_check::api::{FrameAction, ScanPacer};

#[test]
fn a_slow_reader_skips_recognition_without_blocking_the_viewfinder() {
    let mut pacer = ScanPacer::default();
    let frame = Duration::from_millis;
    assert_eq!(pacer.frame(frame(0)), FrameAction::Preview);
    assert!(!pacer.finish());
    assert!(pacer.ready());
    assert_eq!(pacer.frame(frame(10)), FrameAction::PreviewAndRead);
    assert!(!pacer.ready());
    for elapsed in (40..2_000).step_by(30) {
        assert_eq!(pacer.frame(frame(elapsed)), FrameAction::Preview);
    }
    assert!(pacer.finish());
    assert!(!pacer.finish());
    assert_eq!(pacer.frame(frame(2_000)), FrameAction::PreviewAndRead);
}

#[test]
fn a_fast_reader_waits_for_the_sampling_interval() {
    let mut pacer = ScanPacer::default();
    assert!(pacer.ready());
    assert!(!pacer.ready());
    assert_eq!(pacer.frame(Duration::ZERO), FrameAction::PreviewAndRead);
    assert!(pacer.finish());
    assert_eq!(
        pacer.frame(Duration::from_millis(199)),
        FrameAction::Preview
    );
    assert_eq!(
        pacer.frame(Duration::from_millis(200)),
        FrameAction::PreviewAndRead
    );
}
