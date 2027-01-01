// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Two synthetic inventories for local article searches.

use std::io::BufRead;

use spwk_depot_inventory_policy::api::ArticleId;

use crate::GalleryResult;
use crate::catalogue::Message;
use crate::fields;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Collection {
    Private,
    Club,
}

impl Collection {
    pub(super) const ALL: [Self; 2] = [Self::Private, Self::Club];

    #[must_use]
    pub(super) const fn key(self) -> &'static str {
        match self {
            Self::Private => "private",
            Self::Club => "club",
        }
    }

    #[must_use]
    pub(super) const fn name(self) -> Message {
        match self {
            Self::Private => Message::FIND_PRIVATE,
            Self::Club => Message::FIND_CLUB,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Tag {
    Set,
    H0,
}

impl Tag {
    pub(super) const ALL: [Self; 2] = [Self::Set, Self::H0];

    #[must_use]
    pub(super) const fn key(self) -> &'static str {
        match self {
            Self::Set => "set",
            Self::H0 => "h0",
        }
    }

    #[must_use]
    pub(super) const fn label(self) -> &'static str {
        match self {
            Self::Set => "Set A",
            Self::H0 => "H0",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Variant {
    pub(super) id: ArticleId,
    pub(super) name: &'static str,
    pub(super) number: Option<&'static str>,
    pub(super) gtin: Option<&'static str>,
    pub(super) tags: &'static [Tag],
}

const PRIVATE: &[Variant] = &[
    Variant {
        id: ArticleId(1),
        name: "Rheingold A4",
        number: Some("000-A"),
        gtin: Some("00120340"),
        tags: &[Tag::Set, Tag::H0],
    },
    Variant {
        id: ArticleId(2),
        name: "Westbahnhof",
        number: None,
        gtin: None,
        tags: &[],
    },
    Variant {
        id: ArticleId(3),
        name: "Rheingold B4",
        number: Some("000-A"),
        gtin: Some("00120340"),
        tags: &[Tag::Set],
    },
];

const CLUB: &[Variant] = &[Variant {
    id: ArticleId(1),
    name: "Silberling AB",
    number: Some("000-A"),
    gtin: Some("0123456789012"),
    tags: &[Tag::H0],
}];

#[derive(Debug)]
pub(super) struct Search {
    pub(super) collection: Collection,
    pub(super) query: String,
    pub(super) tags: Vec<Tag>,
}

impl Search {
    pub(super) fn read(mut input: impl BufRead) -> GalleryResult<Self> {
        let (key, query) = fields::pair(&mut input)?;
        let collection = Collection::ALL
            .into_iter()
            .find(|group| group.key() == key)
            .ok_or("unknown inventory")?;
        let (first, second) = fields::pair(&mut input)?;
        if !input.fill_buf()?.is_empty() {
            return Err("unexpected search data".into());
        }
        if first == "clear" && second.is_empty() {
            return Ok(Self {
                collection,
                query: String::new(),
                tags: Vec::new(),
            });
        }
        let mut tags = Vec::new();
        let [first_tag, second_tag] = Tag::ALL;
        for (tag, value) in [(first_tag, first), (second_tag, second)] {
            if value == tag.key() {
                tags.push(tag);
            } else if !value.is_empty() {
                return Err("invalid search filter".into());
            }
        }
        Ok(Self {
            collection,
            query,
            tags,
        })
    }

    #[must_use]
    pub(super) fn results(&self) -> Vec<&'static Variant> {
        let variants = match self.collection {
            Collection::Private => PRIVATE,
            Collection::Club => CLUB,
        };
        let term = self.query.as_str();
        variants
            .iter()
            .filter(|v| {
                (v.name.contains(term) || v.number == Some(term) || v.gtin == Some(term))
                    && self.tags.iter().all(|tag| v.tags.contains(tag))
            })
            .collect()
    }
}
