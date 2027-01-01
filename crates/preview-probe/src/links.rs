// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Check administrative link state in the worker's network namespace.

use std::collections::BTreeSet;

use crate::ProbeResult;

pub(super) fn verify(
    devices: &str,
    mut read: impl FnMut(&str) -> ProbeResult<String>,
) -> ProbeResult<()> {
    let mut rows = devices.lines();
    if !rows.next().is_some_and(|line| line.starts_with("Inter-|"))
        || !rows
            .next()
            .is_some_and(|line| line.trim_start().starts_with("face |bytes"))
        || !devices.ends_with('\n')
    {
        return Err("missing or incomplete network device list".into());
    }
    let mut seen = BTreeSet::new();
    let mut loopbacks = 0;
    for row in rows {
        let name = device(row)?;
        if !seen.insert(name) {
            return Err("duplicate network device".into());
        }
        let flags = read(&format!("/sys/class/net/{name}/flags"))?;
        match link(&flags)? {
            Link::Loopback => loopbacks += 1,
            Link::Disabled => {}
        }
    }
    if loopbacks != 1 {
        return Err("expected one enabled loopback interface".into());
    }
    Ok(())
}

fn device(row: &str) -> ProbeResult<&str> {
    // Linux net/core/net-procfs.c reports eight receive and eight transmit counters.
    const COUNTERS: usize = 16;
    const IFNAMSIZ: usize = 16;

    let (name, counts) = row
        .trim_start()
        .split_once(':')
        .ok_or("invalid device row")?;
    if matches!(name, "" | "." | "..")
        || name.len() >= IFNAMSIZ
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
        || counts.split_ascii_whitespace().count() != COUNTERS
        || !counts
            .split_ascii_whitespace()
            .all(|n| n.parse::<u64>().is_ok())
    {
        return Err("invalid device row".into());
    }
    Ok(name)
}

enum Link {
    Loopback,
    Disabled,
}

fn link(flags: &str) -> ProbeResult<Link> {
    // Linux UAPI if.h and the sysfs "%#x\n" representation.
    const IFF_UP: u32 = 1 << 0;
    const IFF_LOOPBACK: u32 = 1 << 3;

    let value = flags
        .strip_suffix('\n')
        .ok_or("incomplete interface flags")?;
    if value == "0" {
        return Ok(Link::Disabled);
    }
    let digits = value.strip_prefix("0x").ok_or("invalid interface flags")?;
    if !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("invalid interface flags".into());
    }
    let mask = u32::from_str_radix(digits, 16)?;
    match (mask & IFF_LOOPBACK != 0, mask & IFF_UP != 0) {
        (true, true) => Ok(Link::Loopback),
        (false, false) => Ok(Link::Disabled),
        (true, false) => Err("loopback is down".into()),
        (false, true) => Err("unexpected enabled network interface".into()),
    }
}
