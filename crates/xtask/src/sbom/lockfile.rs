// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Read archive checksums from Cargo's generated version 4 package records.

use std::collections::BTreeMap;

use super::{CheckResult, REGISTRY};

const SHA256_DIGITS: usize = 64;

pub(super) type Archives<'a> = BTreeMap<(&'a str, &'a str), &'a str>;

pub(super) fn archives(locked: &str) -> CheckResult<Archives<'_>> {
    let mut archives = Archives::new();
    let mut records = locked.split("[[package]]");
    let header = records.next().ok_or("missing lock file header")?;
    let mut fields = header
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'));
    if fields.next() != Some("version = 4") || fields.next().is_some() {
        return Err("unsupported Cargo.lock header".into());
    }
    for record in records {
        let mut lines = record.lines().filter(|line| !line.is_empty());
        let name = field(lines.next(), "name")?;
        let version = field(lines.next(), "version")?;
        let Some(source) = lines.next() else { continue };
        if source == "dependencies = [" {
            continue;
        }
        if field(Some(source), "source")? != REGISTRY {
            return Err("unexpected registry in Cargo.lock".into());
        }
        let digest = field(lines.next(), "checksum")?;
        if digest.len() != SHA256_DIGITS || !digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err("invalid crates.io SHA-256 checksum".into());
        }
        if lines.next().is_some_and(|next| next != "dependencies = [") {
            return Err("unexpected field after Cargo.lock checksum".into());
        }
        if archives.insert((name, version), digest).is_some() {
            return Err("duplicate crates.io package in Cargo.lock".into());
        }
    }
    Ok(archives)
}

fn field<'a>(line: Option<&'a str>, key: &str) -> CheckResult<&'a str> {
    line.and_then(|entry| entry.strip_prefix(key))
        .and_then(|value| value.strip_prefix(" = \""))
        .and_then(|quoted| quoted.strip_suffix('"'))
        .ok_or_else(|| format!("missing or unexpected Cargo.lock field {key}").into())
}
