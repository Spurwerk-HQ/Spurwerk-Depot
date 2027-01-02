// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reachable choices for one pair of synthetic catalogue records.

use crate::catalogue::Language;

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Side {
    Source,
    Target,
}

impl Side {
    pub(super) const ALL: [Self; 2] = [Self::Source, Self::Target];

    #[must_use]
    pub(super) const fn designation(self) -> &'static str {
        match self {
            Self::Source => "Rungenwagen H0",
            Self::Target => "Rungenwagen",
        }
    }

    /// Returns the fixture revisions at confirmation and after subsequent edits.
    #[must_use]
    pub(super) const fn revisions(self) -> [u32; 2] {
        match self {
            Self::Source => [1, 2],
            Self::Target => [2, 4],
        }
    }

    #[must_use]
    const fn key(self) -> &'static str {
        match self {
            Self::Source => "source",
            Self::Target => "target",
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) struct Choices {
    pub(super) name: Side,
    pub(super) number: Side,
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum AdoptedField {
    Name,
    Number,
}

impl AdoptedField {
    pub(super) const ALL: [Self; 2] = [Self::Name, Self::Number];
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum DuplicatePage {
    Compare(Option<Side>, Option<Side>),
    Preview(Choices),
    Joined(Choices),
    Blocked(AdoptedField),
}

impl DuplicatePage {
    pub(super) const START: Self = Self::Compare(None, None);

    pub(super) fn all() -> impl Iterator<Item = Self> {
        let options = [None, Some(Side::Source), Some(Side::Target)];
        let comparisons = options.into_iter().flat_map(move |name| {
            options
                .into_iter()
                .map(move |number| Self::Compare(name, number))
        });
        let results = Side::ALL.into_iter().flat_map(|name| {
            Side::ALL.into_iter().flat_map(move |number| {
                let choices = Choices { name, number };
                [Self::Preview(choices), Self::Joined(choices)]
            })
        });
        comparisons
            .chain(results)
            .chain(AdoptedField::ALL.map(Self::Blocked))
    }

    #[must_use]
    pub(super) fn file(self, language: Language) -> String {
        let tag = language.tag();
        let (stage, name, number) = match self {
            Self::Blocked(field) => {
                let key = match field {
                    AdoptedField::Name => "name",
                    AdoptedField::Number => "number",
                };
                return format!("{tag}-duplicates-blocked-{key}.html");
            }
            Self::Compare(None, None) => return format!("{tag}-duplicates.html"),
            Self::Compare(name, number) => ("compare", name, number),
            Self::Preview(c) => ("preview", Some(c.name), Some(c.number)),
            Self::Joined(c) => ("joined", Some(c.name), Some(c.number)),
        };
        let designation = name.map_or("open", Side::key);
        let product = number.map_or("open", Side::key);
        format!("{tag}-duplicates-{stage}-{designation}-{product}.html")
    }
}
