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

    pub(super) fn name(self, language: Language) -> String {
        let suffix = match self {
            Self::All(Locomotive::Standard) => "",
            Self::All(Locomotive::Modified) => "-002",
            Self::Fitted => "-fitted",
        };
        format!("{}{suffix}.html", language.tag())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Destination {
    Layout,
    Workshop,
}

impl Destination {
    pub(super) const ALL: [Self; 2] = [Self::Layout, Self::Workshop];

    pub(super) const fn slug(self) -> &'static str {
        match self {
            Self::Layout => "layout",
            Self::Workshop => "workshop",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum MovementReview {
    Pending,
    Confirm(Destination),
    Result(Destination),
}

impl MovementReview {
    fn all() -> impl Iterator<Item = Self> {
        let decisions = Destination::ALL
            .into_iter()
            .flat_map(|choice| [Self::Confirm(choice), Self::Result(choice)]);
        std::iter::once(Self::Pending).chain(decisions)
    }

    pub(super) fn name(self, language: Language) -> String {
        let tag = language.tag();
        match self {
            Self::Pending => format!("{tag}-move.html"),
            Self::Confirm(choice) => format!("{tag}-move-{}.html", choice.slug()),
            Self::Result(choice) => format!("{tag}-move-{}-result.html", choice.slug()),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Column {
    Number,
    Length,
}

impl Column {
    pub(super) const fn slug(self) -> &'static str {
        match self {
            Self::Number => "number",
            Self::Length => "length",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Order {
    Ascending,
    Descending,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Sort(pub(super) Column, pub(super) Order);

impl Sort {
    pub(super) const DEFAULT: Self = Self(Column::Number, Order::Ascending);

    fn all() -> impl Iterator<Item = Self> {
        [Column::Number, Column::Length]
            .into_iter()
            .flat_map(|column| {
                [Order::Ascending, Order::Descending].map(|order| Self(column, order))
            })
    }

    pub(super) fn name(self, language: Language) -> String {
        let suffix = match self {
            Self(Column::Number, Order::Ascending) => "",
            Self(Column::Number, Order::Descending) => "-reverse",
            Self(Column::Length, Order::Ascending) => "-length",
            Self(Column::Length, Order::Descending) => "-length-reverse",
        };
        format!("{}-results{suffix}.html", language.tag())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum PositionTrial {
    Vacant,
    Short,
    Unknown,
    Occupied,
}

impl PositionTrial {
    pub(super) const ALL: [Self; 4] = [Self::Vacant, Self::Short, Self::Unknown, Self::Occupied];

    pub(super) fn name(self, language: Language) -> String {
        let suffix = match self {
            Self::Vacant => "",
            Self::Short => "-short",
            Self::Unknown => "-unknown",
            Self::Occupied => "-occupied",
        };
        format!("{}-place{suffix}.html", language.tag())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Page {
    Placement {
        language: Language,
        trial: PositionTrial,
    },
    Placed {
        language: Language,
    },
    Results {
        language: Language,
        sort: Sort,
    },
    Vehicle {
        language: Language,
        selection: Selection,
    },
    Wagon {
        language: Language,
    },
    Movement {
        language: Language,
        review: MovementReview,
    },
}

impl Page {
    pub(super) fn all() -> impl Iterator<Item = Self> {
        Language::ALL.into_iter().flat_map(|language| {
            let vehicles = Locomotive::ALL
                .into_iter()
                .map(Selection::All)
                .chain([Selection::Fitted])
                .map(move |selection| Self::Vehicle {
                    language,
                    selection,
                });
            let movements =
                MovementReview::all().map(move |review| Self::Movement { language, review });
            let positions = PositionTrial::ALL
                .into_iter()
                .map(move |trial| Self::Placement { language, trial });
            let tables = Sort::all().map(move |sort| Self::Results { language, sort });
            vehicles
                .chain([Self::Wagon { language }])
                .chain(movements)
                .chain(tables)
                .chain(positions)
                .chain([Self::Placed { language }])
        })
    }

    pub(super) fn named(name: &str) -> Option<Self> {
        Self::all().find(|page| page.name() == name)
    }

    pub(super) fn name(self) -> String {
        match self {
            Self::Vehicle {
                language,
                selection,
            } => selection.name(language),
            Self::Results { language, sort } => sort.name(language),
            Self::Placement { language, trial } => trial.name(language),
            Self::Placed { language } => format!("{}-placed.html", language.tag()),
            Self::Wagon { language } => format!("{}-wagon.html", language.tag()),
            Self::Movement { language, review } => review.name(language),
        }
    }
}
