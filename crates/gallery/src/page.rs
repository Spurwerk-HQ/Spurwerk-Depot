// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Closed set of local gallery routes.

use crate::catalogue::Language;
use crate::sample::Locomotive;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Selection {
    All(Locomotive),
    Fitted,
}

impl Selection {
    pub(super) fn selected(self) -> Option<Locomotive> {
        match self {
            Self::All(item) => Some(item),
            Self::Fitted => self.results().next(),
        }
    }

    pub(super) fn results(self) -> impl Iterator<Item = Locomotive> {
        Locomotive::ALL.into_iter().filter(move |item| match self {
            Self::All(_) => true,
            Self::Fitted => item.drive().is_fitted(),
        })
    }

    fn suffix(self) -> &'static str {
        match self {
            Self::All(Locomotive::Standard) => "",
            Self::All(Locomotive::Modified) => "-002",
            Self::Fitted => "-fitted",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Page {
    pub(super) language: Language,
    pub(super) selection: Selection,
}

impl Page {
    pub(super) fn all() -> impl Iterator<Item = Self> {
        Language::ALL.into_iter().flat_map(|language| {
            Locomotive::ALL
                .into_iter()
                .map(Selection::All)
                .chain([Selection::Fitted])
                .map(move |selection| Self {
                    language,
                    selection,
                })
        })
    }

    pub(super) fn named(name: &str) -> Option<Self> {
        Self::all().find(|page| page.name() == name)
    }

    pub(super) fn name(self) -> String {
        format!("{}{}.html", self.language.tag(), self.selection.suffix())
    }
}
