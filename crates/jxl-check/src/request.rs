// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Fixed operations for the synthetic JPEG trial.

use std::ffi::{OsStr, OsString};

use crate::Trial;
use crate::codec::Effort;

pub(super) enum Request {
    Study(Effort),
    Original,
    Backup,
    Retention,
    Allocation,
    Previews,
}

impl Request {
    pub(super) fn parse(mut args: impl Iterator<Item = OsString>) -> Trial<Self> {
        match (args.next().as_deref().and_then(OsStr::to_str), args.next()) {
            (Some("5"), None) => Ok(Self::Study(Effort::Five)),
            (Some("7"), None) => Ok(Self::Study(Effort::Seven)),
            (Some("9"), None) => Ok(Self::Study(Effort::Nine)),
            (Some("--thumbnail-original"), None) => Ok(Self::Original),
            (Some("--thumbnail-backup"), None) => Ok(Self::Backup),
            (Some("--retention"), None) => Ok(Self::Retention),
            (Some("--allocation"), None) => Ok(Self::Allocation),
            (Some("--preview-fixtures"), None) => Ok(Self::Previews),
            _ => Err("expected one JPEG trial operation".into()),
        }
    }
}
