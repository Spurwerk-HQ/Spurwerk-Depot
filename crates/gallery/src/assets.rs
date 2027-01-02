// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Local styles, fonts and licences shared across offline pages.

use std::fs;
use std::io;
use std::path::Path;

use crate::GalleryResult;
use crate::catalogue::Language;

pub(super) fn export_pages<P: Copy, I: Iterator<Item = P>>(
    directory: &Path,
    pages: impl Fn() -> I,
    name: impl Fn(P, Language) -> String,
    render: impl Fn(Language, P) -> GalleryResult<String>,
) -> GalleryResult<()> {
    fs::create_dir(directory)?;
    for language in Language::ALL {
        for page in pages() {
            fs::write(
                directory.join(name(page, language)),
                render(language, page)?,
            )?;
        }
    }
    export(directory)?;
    Ok(())
}

pub(super) const STYLESHEET: &str = concat!(
    include_str!("../assets/tokens-radio.css"),
    include_str!("../assets/flieder.css"),
    include_str!("../assets/layout.css"),
    include_str!("theme.css"),
    include_str!("controls.css"),
    "\n@media print {\n",
    include_str!("../assets/publication.css"),
    "}\n",
);

const FILES: &[(&str, &[u8])] = &[
    ("theme.css", STYLESHEET.as_bytes()),
    (
        "NotoSans-Regular.ttf",
        include_bytes!("../assets/NotoSans-Regular.ttf"),
    ),
    (
        "NotoSans-SemiBold.ttf",
        include_bytes!("../assets/NotoSans-SemiBold.ttf"),
    ),
    (
        "NotoSansMono-Regular.ttf",
        include_bytes!("../assets/NotoSansMono-Regular.ttf"),
    ),
    ("OFL.txt", include_bytes!("../assets/OFL.txt")),
    (
        "LICENSE-Flieder.txt",
        include_bytes!("../assets/LICENSE-Flieder.txt"),
    ),
    (
        "LICENSE-Tabler.txt",
        include_bytes!("../assets/LICENSE-Tabler.txt"),
    ),
];

pub(super) fn export(directory: &Path) -> io::Result<()> {
    for (name, data) in FILES {
        fs::write(directory.join(name), data)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{FILES, STYLESHEET};

    #[test]
    fn result_density_and_selection_fill_only_apply_on_screen() {
        let controls = include_str!("controls.css");
        let print = include_str!("../assets/publication.css");
        let layout = include_str!("../assets/layout.css");
        let (_, screen) = controls
            .split_once("@media screen {")
            .expect("screen styles");
        let (screen, _) = screen.split_once("\n}").expect("end of screen styles");
        for rule in [
            ".results :is(th, td) { padding-inline: calc(var(--gap) / 2);",
            ".results tr:has(:checked) { background: var(--flieder-selection);",
        ] {
            assert!(screen.contains(rule), "missing screen rule {rule}");
            assert_eq!(controls.matches(rule).count(), 1, "duplicate rule {rule}");
        }
        assert!(layout.contains("--document-table-x: 8pt;"));
        assert!(layout.contains("--document-table-y: 6pt;"));
        assert!(print.contains("padding: var(--document-table-y) var(--document-table-x);"));
        assert!(print.contains("background-color: var(--flieder-document-stripe);"));
    }

    #[test]
    fn the_gallery_carries_each_local_font_once_with_the_required_notices() {
        let mut files = BTreeSet::new();
        for &(name, data) in FILES {
            assert!(files.insert(name) && !data.is_empty(), "{name}");
        }
        for reference in STYLESHEET.split("url(").skip(1) {
            let (path, _) = reference.split_once(')').expect("font URL");
            assert!(files.remove(path.trim_matches('"')), "{path}");
        }
        for notice in ["OFL.txt", "LICENSE-Tabler.txt", "LICENSE-Flieder.txt"] {
            assert!(files.remove(notice), "required notice {notice}");
        }
        assert_eq!(files, BTreeSet::from(["theme.css"]));
    }
}
