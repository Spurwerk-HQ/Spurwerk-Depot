// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Writes the synthetic print samples to a new directory.

use std::env;
use std::error::Error;
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;

use spwk_depot_label_check::api;

fn main() -> Result<(), Box<dyn Error>> {
    let path = destination(env::args_os().skip(1))?;
    let sheets = api::sheets()?;
    fs::create_dir(&path)?;
    for (name, html) in [
        ("a4.html", sheets.a4),
        ("roll.html", sheets.roll),
        ("roll-62mm.html", sheets.roll_62mm),
    ] {
        let mut file = File::create_new(path.join(name))?;
        file.write_all(html.as_bytes())?;
        file.flush()?;
    }
    Ok(())
}

fn destination(args: impl IntoIterator<Item = OsString>) -> Result<PathBuf, &'static str> {
    let mut args = args.into_iter();
    match (args.next(), args.next()) {
        (Some(path), None) if !path.is_empty() => Ok(path.into()),
        _ => Err("usage: spwk-depot-label-check <new-directory>"),
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;
    use std::path::Path;

    #[test]
    fn requires_exactly_one_nonempty_directory_argument() {
        assert!(super::destination([]).is_err());
        assert!(super::destination([OsString::new()]).is_err());
        assert!(super::destination(["first".into(), "second".into()]).is_err());
        assert_eq!(
            super::destination(["sheets".into()]).unwrap(),
            Path::new("sheets")
        );
    }
}
