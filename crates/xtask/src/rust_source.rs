// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Licence headers and source width for the workspace and isolated trials.

use std::fs;
use std::path::{Path, PathBuf};

use crate::CheckResult;

const MAX_COLUMNS: usize = 100;
const HEADER: &str = concat!(
    "// SPDX-License-Identifier: GPL-3.0-or-later\n",
    "// SPDX-FileCopyrightText: The Spurwerk contributors\n\n",
);

/// Checks every Rust source file in the repository listing.
///
/// # Errors
/// Returns the first unreadable or non-compliant path.
pub(super) fn check(files: &[PathBuf]) -> CheckResult {
    let rust_files = files
        .iter()
        .filter(|file| file.extension().is_some_and(|ext| ext == "rs"));
    for file in rust_files {
        let source = fs::read_to_string(file)
            .map_err(|error| format!("Cannot read {} ({error})", file.display()))?;
        check_file(file, &source)?;
    }
    Ok(())
}

fn check_file(file: &Path, source: &str) -> CheckResult {
    if !source
        .lines()
        .take(HEADER.lines().count())
        .eq(HEADER.lines())
    {
        return Err(format!("{} lacks its SPDX header", file.display()).into());
    }
    let numbered_lines = source.lines().enumerate();
    for (index, line) in numbered_lines {
        if line.chars().nth(MAX_COLUMNS).is_some() {
            let number = index + 1;
            return Err(
                format!("{}:{number} exceeds {MAX_COLUMNS} columns", file.display()).into(),
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{HEADER, check_file};

    #[test]
    fn checks_text_columns_even_in_a_literal() {
        let path = Path::new("trial.rs");
        for newline in ["\n", "\r\n"] {
            let header = HEADER.replace('\n', newline);
            let accepted = format!("{header}\"{}\"", "ä".repeat(98));
            check_file(path, &accepted).unwrap();
            let rejected = format!("{accepted};");
            let error = check_file(path, &rejected).unwrap_err();
            assert!(error.to_string().contains("trial.rs:4"));
        }
    }

    #[test]
    fn read_failure_identifies_the_source_file() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml/unreadable.rs");
        let failure = super::check(&[path]).unwrap_err();
        assert!(failure.to_string().contains("unreadable.rs"));
    }

    #[test]
    fn requires_both_licence_lines() {
        assert!(check_file(Path::new("trial.rs"), "fn main() {}").is_err());
    }
}
