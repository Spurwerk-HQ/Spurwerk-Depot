// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Discoverable offline gallery export.

use std::process::Command;

#[test]
fn duplicate_tests_require_a_new_directory() {
    let output = Command::new(env!("CARGO_BIN_EXE_spwk-depot-gallery"))
        .arg("--duplicate-pages")
        .output()
        .expect("gallery invocation");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("--duplicate-pages <new directory>"));
}
