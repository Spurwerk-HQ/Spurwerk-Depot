// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Controls that must hold before either entry point can run.

use super::{Scratch, verify};

const SETTINGS: &str = "image|65532:65532|false|none|false|true|no-new-privileges,|none|";

#[test]
fn accepts_only_the_requested_private_filesystem() {
    let worker = format!("{SETTINGS}/scratch,");
    verify(SETTINGS, "image", Scratch::Absent).unwrap();
    verify(&worker, "image", Scratch::Private).unwrap();
    assert!(verify(SETTINGS, "image", Scratch::Private).is_err());
    assert!(verify(&worker, "image", Scratch::Absent).is_err());
    assert!(verify(&format!("{worker}/tmp,"), "image", Scratch::Private).is_err());
}

#[test]
fn rejects_missing_or_changed_engine_evidence() {
    let fields = SETTINGS.split('|').collect::<Vec<_>>();
    for (index, replacement) in [
        "other",
        "0:0",
        "true",
        "bridge",
        "true",
        "false",
        "no-new-privileges,seccomp=unconfined,",
        "extra",
        "/unexpected,",
    ]
    .into_iter()
    .enumerate()
    {
        let mut changed = fields.clone();
        changed[index] = replacement;
        assert!(verify(&changed.join("|"), "image", Scratch::Absent).is_err());
        changed.remove(index);
        assert!(verify(&changed.join("|"), "image", Scratch::Absent).is_err());
    }
    for option in [
        "",
        "no-new-privileges:false,",
        "no-new-privileges,no-new-privileges,",
    ] {
        let changed = SETTINGS.replace("no-new-privileges,", option);
        assert!(verify(&changed, "image", Scratch::Absent).is_err());
    }
    assert!(verify(&SETTINGS.repeat(2), "image", Scratch::Absent).is_err());
}
