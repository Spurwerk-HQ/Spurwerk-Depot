// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Guard the one-file transfer and exact libtest result.

use super::{Driver, check_output, validate_name};
use crate::engine::Engine;

#[test]
fn the_default_run_has_no_driver_and_invalid_requests_never_start_a_cluster() {
    assert!(Driver::parse(std::iter::empty()).unwrap().is_none());
    for args in [
        "--driver",
        "--driver missing",
        "--test file",
        "--driver missing extra",
    ] {
        assert!(Driver::parse(args.split_whitespace().map(Into::into)).is_err());
    }
}

#[test]
fn accept_only_the_compiled_harness_and_no_extra_mount_fields() {
    let binary = "depot_i0_driver_review-0123456789abcdef";
    assert!(validate_name(binary).is_ok());
    for name in [
        "other-0123456789abcdef",
        "depot_i0_driver_review-0123",
        "depot_i0_driver_review-0123456789abcdef.d",
        "depot_i0_driver_review-0123456789abcdeg",
    ] {
        assert!(validate_name(name).is_err());
    }
    let path = std::env::current_dir().unwrap().join(binary);
    let injected = path.with_file_name("mount,rw").join(binary);
    for source in [injected.as_path(), std::path::Path::new(binary)] {
        let error = Driver::from_path(source).err().unwrap();
        assert_eq!(error.to_string(), "invalid driver mount source");
    }
}

#[test]
fn only_the_driver_file_is_exposed_and_only_for_reading() {
    let driver = Driver("/test/depot_i0_driver_review-0123456789abcdef".to_owned());
    for engine in [Engine::Docker, Engine::RootlessPodman] {
        let command = engine.launch(Some(&driver)).unwrap();
        let args = command.get_args().collect::<Vec<_>>();
        let mounts = args
            .windows(2)
            .filter(|pair| pair[0] == "--mount")
            .collect::<Vec<_>>();
        assert_eq!(mounts.len(), 1);
        assert_eq!(
            mounts[0][1],
            "type=bind,source=/test/depot_i0_driver_review-0123456789abcdef,target=/depot-driver,ro"
        );
        assert!(args.contains(&std::ffi::OsStr::new("--network=none")));
        assert!(args.contains(&std::ffi::OsStr::new("--read-only")));
        assert!(
            !engine
                .launch(None)
                .unwrap()
                .get_args()
                .any(|arg| arg == "--mount")
        );
    }
}

#[test]
fn a_successful_exit_without_the_expected_test_does_not_count() {
    let pass = "test trial::peer_transactions ... ok";
    assert!(check_output(&format!("running 1 test\n{pass}\n")).is_ok());
    for output in [
        "running 0 tests",
        "running 1 test\ntest trial::peer_transactions ... ignored",
        "running 1 test\ntest trial::other ... ok",
        "running 2 tests\ntest trial::peer_transactions ... ok",
    ] {
        assert!(check_output(output).is_err());
    }
}
