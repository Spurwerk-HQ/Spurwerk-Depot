// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Fixed operations for the synthetic JPEG trial.

use std::ffi::{OsStr, OsString};

use crate::Trial;
use crate::codec::Effort;

pub(super) enum Request {
    Study(Effort),
    Additional(Effort),
    Original,
    Backup,
    Retention,
    Limits,
    Allocation,
    Previews,
}

impl Request {
    pub(super) fn parse(mut args: impl Iterator<Item = OsString>) -> Trial<Self> {
        match (args.next().as_deref().and_then(OsStr::to_str), args.next()) {
            (Some("--thumbnail-original"), None) => Ok(Self::Original),
            (Some("--thumbnail-backup"), None) => Ok(Self::Backup),
            (Some("--retention"), None) => Ok(Self::Retention),
            (Some("--limits"), None) => Ok(Self::Limits),
            (Some("--allocation"), None) => Ok(Self::Allocation),
            (Some("--preview-fixtures"), None) => Ok(Self::Previews),
            (Some(operation), None) => match operation.strip_prefix("--additional-") {
                Some(effort) => Ok(Self::Additional(parse_effort(effort)?)),
                None => Ok(Self::Study(parse_effort(operation)?)),
            },
            _ => Err("expected one JPEG trial operation".into()),
        }
    }
}

fn parse_effort(value: &str) -> Trial<Effort> {
    match value {
        "5" => Ok(Effort::Five),
        "7" => Ok(Effort::Seven),
        "9" => Ok(Effort::Nine),
        _ => Err("expected JPEG XL effort 5, 7 or 9".into()),
    }
}
