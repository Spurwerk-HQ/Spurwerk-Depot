// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Require explicit consent and a loopback-only network namespace before connecting.

use std::ffi::OsStr;
use std::fs;
use std::io;

pub(super) fn require_consent(value: Option<&OsStr>) -> io::Result<()> {
    if value != Some(OsStr::new("1")) {
        return Err(io::Error::other(
            "set SPWK_I0_DISPOSABLE_DRIVER=1 in the test container only",
        ));
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum NetworkEntry {
    BondingControl,
    Disabled,
    EnabledLoopback,
}

pub(super) fn regular_file(name: &OsStr) -> io::Result<NetworkEntry> {
    if name == "bonding_masters" {
        return Ok(NetworkEntry::BondingControl);
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        "unexpected regular file in /sys/class/net",
    ))
}

pub(super) fn interface(flags: &str) -> io::Result<NetworkEntry> {
    // Linux UAPI include/uapi/linux/if.h, exported as "%#x\n" by net/core/net-sysfs.c.
    const IFF_UP: u32 = 1 << 0;
    const IFF_LOOPBACK: u32 = 1 << 3;

    let invalid = || io::Error::new(io::ErrorKind::InvalidData, "invalid sysfs interface flags");
    let line = flags.strip_suffix('\n').ok_or_else(invalid)?;
    let digits = if line == "0" {
        line
    } else {
        line.strip_prefix("0x").ok_or_else(invalid)?
    };
    if !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(invalid());
    }
    let bits = u32::from_str_radix(digits, 16)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    match (bits & IFF_LOOPBACK != 0, bits & IFF_UP != 0) {
        (true, true) => Ok(NetworkEntry::EnabledLoopback),
        (false, false) => Ok(NetworkEntry::Disabled),
        (true, false) => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "loopback is down",
        )),
        (false, true) => Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "another network interface is up",
        )),
    }
}

pub(super) fn require_loopback(
    entries: impl IntoIterator<Item = io::Result<NetworkEntry>>,
) -> io::Result<()> {
    let mut found = false;
    for entry in entries {
        match entry? {
            NetworkEntry::EnabledLoopback if found => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "multiple loopback interfaces",
                ));
            }
            NetworkEntry::EnabledLoopback => found = true,
            NetworkEntry::Disabled | NetworkEntry::BondingControl => {}
        }
    }
    if !found {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "missing enabled loopback interface",
        ));
    }
    Ok(())
}

fn network_entry(entry: io::Result<fs::DirEntry>) -> io::Result<NetworkEntry> {
    let entry = entry?;
    let kind = entry.file_type()?;
    if kind.is_file() {
        return regular_file(&entry.file_name());
    }
    if !kind.is_symlink() && !kind.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "unexpected sysfs network entry",
        ));
    }
    interface(&fs::read_to_string(entry.path().join("flags"))?)
}

pub(super) fn require_namespace(consent: Option<&OsStr>) -> io::Result<()> {
    require_consent(consent)?;
    let interfaces = fs::read_dir("/sys/class/net")?;
    require_loopback(interfaces.map(network_entry))
}

#[test]
fn rejects_missing_or_inexact_consent() {
    for value in [None, Some(""), Some("0"), Some("true"), Some("1 ")] {
        assert!(require_namespace(value.map(OsStr::new)).is_err());
    }
    assert!(require_consent(Some(OsStr::new("1"))).is_ok());
}

#[test]
fn accepts_enabled_loopback_with_disabled_devices_and_bonding_control() {
    let entries = [
        regular_file(OsStr::new("bonding_masters")),
        interface("0x90\n"),
        interface("0x10049\n"),
        interface("0\n"),
    ];
    require_loopback(entries).unwrap();
    require_loopback([interface("0x9\n")]).unwrap();
}

#[test]
fn rejects_another_enabled_device_in_either_order() {
    for entries in [
        [interface("0x9\n"), interface("0x1003\n")],
        [interface("0x1\n"), interface("0x9\n")],
    ] {
        assert!(require_loopback(entries).is_err());
    }
}

#[test]
fn requires_exactly_one_enabled_loopback() {
    assert!(require_loopback([]).is_err());
    assert!(require_loopback([interface("0x80\n")]).is_err());
    assert!(require_loopback([interface("0x8\n")]).is_err());
    assert!(require_loopback([interface("0x9\n"), interface("0x9\n")]).is_err());
    assert!(require_loopback([interface("0x9\n"), interface("0x8\n")]).is_err());
}

#[test]
fn rejects_malformed_or_truncated_flags() {
    for flags in [
        "",
        "9\n",
        "0x9",
        "0x\n",
        "0x+9\n",
        "0xg\n",
        "0x100000000\n",
        "0x9\n0x0\n",
    ] {
        assert!(interface(flags).is_err(), "unexpected flags {flags:?}");
    }
}

#[test]
fn rejects_unexpected_regular_files() {
    assert!(regular_file(OsStr::new("flags")).is_err());
    assert!(regular_file(OsStr::new("bonding_masters.old")).is_err());
}

#[test]
fn a_partial_interface_list_fails_closed() {
    let failure = Err(io::Error::other("incomplete directory"));
    let error = require_loopback([interface("0x9\n"), failure]).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::Other);
}
