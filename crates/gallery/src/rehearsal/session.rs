// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Bounded standard streams for one synthetic offline browser session.

use std::io::{BufRead, Write};

use super::Trial;
use crate::GalleryResult;
use crate::catalogue::Language;

const MAX_ACTIONS: usize = 64;

pub(crate) fn run(
    language: Language,
    mut input: impl BufRead,
    mut output: impl Write,
) -> GalleryResult<()> {
    let mut trial = Trial::new(language);
    let mut remaining = MAX_ACTIONS;
    loop {
        output.write_all(trial.html()?.as_bytes())?;
        output.write_all(&[0])?;
        output.flush()?;
        if input.fill_buf()?.is_empty() {
            return Ok(());
        }
        remaining = remaining.checked_sub(1).ok_or("trial limit exceeded")?;
        let (action, value) = crate::fields::pair(&mut input)?;
        trial.submit(&action, &value)?;
    }
}
