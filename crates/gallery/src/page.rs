// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Closed set of local gallery routes.

use crate::catalogue::Language;
use crate::sample::{Locomotive, Wagon};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct WagonRoute {
    pub(super) language: Language,
    pub(super) wagon: Wagon,
}

impl std::fmt::Display for WagonRoute {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(self.language.tag())?;
        match self.wagon {
            Wagon::First => Ok(()),
            Wagon::Second => out.write_str("-004"),
        }
    }
}

impl WagonRoute {
    pub(super) const fn localised(self, language: Language) -> Self {
        Self { language, ..self }
    }

    fn pages(self) -> impl Iterator<Item = Page> {
        let movements = MovementReview::all().map(move |review| Page::Movement {
            route: self,
            review,
        });
        let positions = PositionTrial::ALL
            .into_iter()
            .map(move |trial| Page::Placement { route: self, trial });
        [Page::Wagon(self), Page::Locate(self), Page::Placed(self)]
            .into_iter()
            .chain(positions)
            .chain(movements)
    }
}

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

    pub(super) fn name(self, route: WagonRoute) -> String {
        match self {
            Self::Pending => format!("{route}-move.html"),
            Self::Confirm(choice) => format!("{route}-move-{}.html", choice.slug()),
            Self::Result(choice) => format!("{route}-move-{}-result.html", choice.slug()),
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

    pub(super) fn name(self, route: WagonRoute) -> String {
        let suffix = match self {
            Self::Vacant => "",
            Self::Short => "-short",
            Self::Unknown => "-unknown",
            Self::Occupied => "-occupied",
        };
        format!("{route}-place{suffix}.html")
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Page {
    Placement {
        route: WagonRoute,
        trial: PositionTrial,
    },
    Locate(WagonRoute),
    Placed(WagonRoute),
    Results {
        language: Language,
        sort: Sort,
    },
    Vehicle {
        language: Language,
        selection: Selection,
    },
    Wagon(WagonRoute),
    Movement {
        route: WagonRoute,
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
            let wagons = Wagon::ALL
                .into_iter()
                .flat_map(move |wagon| WagonRoute { language, wagon }.pages());
            let tables = Sort::all().map(move |sort| Self::Results { language, sort });
            vehicles.chain(wagons).chain(tables)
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
            Self::Placement { route, trial } => trial.name(route),
            Self::Locate(route) => format!("{route}-locate.html"),
            Self::Placed(route) => format!("{route}-placed.html"),
            Self::Wagon(route) => format!("{route}-wagon.html"),
            Self::Movement { route, review } => review.name(route),
        }
    }
}
