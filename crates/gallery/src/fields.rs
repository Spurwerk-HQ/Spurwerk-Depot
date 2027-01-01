// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Byte limits and text validation for local gallery test inputs.

use std::io::{self, BufRead, Read};

const ACTION_BYTES: u64 = 32;
pub(super) const VALUE_BYTES: u64 = 256;

pub(super) fn pair(input: &mut impl BufRead) -> io::Result<(String, String)> {
    let action = terminated(input, ACTION_BYTES)?;
    let value = terminated(input, VALUE_BYTES)?;
    Ok((action, value))
}

pub(super) fn single(input: impl Read, limit: u64) -> io::Result<String> {
    let mut bytes = Vec::new();
    let mut bounded = bounded(input, limit)?;
    bounded.read_to_end(&mut bytes)?;
    if bounded.limit() == 0 {
        return Err(invalid());
    }
    text(bytes)
}

fn terminated(input: &mut impl BufRead, limit: u64) -> io::Result<String> {
    let mut bytes = Vec::new();
    bounded(input, limit)?.read_until(0, &mut bytes)?;
    if bytes.pop() != Some(0) {
        return Err(invalid());
    }
    text(bytes)
}

fn bounded<R: Read>(input: R, limit: u64) -> io::Result<io::Take<R>> {
    Ok(input.take(limit.checked_add(1).ok_or_else(invalid)?))
}

fn text(bytes: Vec<u8>) -> io::Result<String> {
    let value = String::from_utf8(bytes).map_err(|_encoding| invalid())?;
    if value.chars().any(char::is_control) {
        return Err(invalid());
    }
    Ok(value)
}

fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "expected a bounded text field")
}
