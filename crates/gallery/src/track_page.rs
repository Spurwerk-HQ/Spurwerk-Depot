// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Closed bilingual routes for the synthetic owner's two boxes.

use spwk_depot_inventory_policy::api::{
    AccountId, ArticleId, Generation, InstanceId, Inventory, InventoryId, LotKey, LotQuantity,
    LotUnit, OriginId, RecordId, SlotId, StockLot,
};

use crate::GalleryResult;
use crate::catalogue::Language;

pub(super) const PER_BOX: u32 = 10;
const TOTAL: u32 = PER_BOX * 2;
const BOX_A: SlotId = SlotId(5);
const BOX_B: SlotId = SlotId(6);
const OWNER: AccountId = AccountId(11);
const TRACKS: LotKey = LotKey {
    instance: InstanceId(5),
    generation: Generation(8),
    inventory: InventoryId(1),
    article: ArticleId(23),
    lot: RecordId(67),
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Direction {
    ToA,
    ToB,
}

impl Direction {
    pub(super) const ALL: [Self; 2] = [Self::ToB, Self::ToA];

    fn slots(self) -> (SlotId, SlotId) {
        match self {
            Self::ToA => (BOX_B, BOX_A),
            Self::ToB => (BOX_A, BOX_B),
        }
    }

    fn slug(self) -> &'static str {
        match self {
            Self::ToA => "ba",
            Self::ToB => "ab",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum TrackPage {
    Overview,
    Choose(Direction),
    Review(Direction, u32),
    Result(Direction, u32),
}

pub(super) struct Counts {
    pub(super) total: u32,
    pub(super) a: u32,
    pub(super) b: u32,
    pub(super) unassigned: u32,
}

fn pieces(count: u32) -> GalleryResult<LotQuantity> {
    Ok(LotQuantity::new(LotUnit::Piece, count.into(), 0)?)
}

impl TrackPage {
    pub(super) fn all() -> impl Iterator<Item = Self> {
        std::iter::once(Self::Overview).chain(Direction::ALL.into_iter().flat_map(|way| {
            let transfers =
                (1..=PER_BOX).flat_map(move |n| [Self::Review(way, n), Self::Result(way, n)]);
            std::iter::once(Self::Choose(way)).chain(transfers)
        }))
    }

    pub(super) fn name(self, language: Language) -> String {
        let tag = language.tag();
        match self {
            Self::Overview => format!("{tag}-tracks.html"),
            Self::Choose(way) => format!("{tag}-tracks-{}.html", way.slug()),
            Self::Review(way, count) => format!("{tag}-tracks-{}-{count}.html", way.slug()),
            Self::Result(way, count) => format!("{tag}-tracks-{}-{count}-done.html", way.slug()),
        }
    }

    pub(super) fn counts(self) -> GalleryResult<Counts> {
        let lot = StockLot::new(TRACKS, OriginId(17), pieces(TOTAL)?);
        let inventory = Inventory::new_with_private_owner(TRACKS.inventory, OWNER);
        let mut places = lot.placed_at(BOX_A);
        places.move_quantity(&inventory, OWNER, BOX_A, BOX_B, pieces(PER_BOX)?)?;
        if let Self::Result(way, count) = self {
            let (from, to) = way.slots();
            places.move_quantity(&inventory, OWNER, from, to, pieces(count)?)?;
        }
        let held = |slot| {
            places
                .stocktake(&inventory, OWNER, slot)
                .ok_or("place unavailable")
        };
        let (a, b) = if let Self::Review(way, count) = self {
            let (from, to) = way.slots();
            let review = places.preview_move(&inventory, OWNER, from, to, pieces(count)?)?;
            match way {
                Direction::ToA => (review.destination_after, review.source_after),
                Direction::ToB => (review.source_after, review.destination_after),
            }
        } else {
            (held(BOX_A)?, held(BOX_B)?)
        };
        let total = u32::try_from(lot.balance().digits())?;
        let a = u32::try_from(a.digits())?;
        let b = u32::try_from(b.digits())?;
        let unassigned = places
            .owner_unassigned(&inventory, OWNER)
            .ok_or("distribution unavailable")?
            .digits()
            .try_into()?;
        Ok(Counts {
            total,
            a,
            b,
            unassigned,
        })
    }
}
