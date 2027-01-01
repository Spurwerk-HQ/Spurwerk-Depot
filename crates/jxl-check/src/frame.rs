// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Dimensions and block geometry of a single-component JPEG fixture.

use spwk_depot_preview_policy::api::{Bytes, Pixels};

use crate::Trial;

const BLOCK_SIDE: u16 = 8;

#[derive(Clone, Copy)]
pub(super) struct Frame {
    pub(super) width: u16,
    pub(super) height: u16,
}

impl Frame {
    pub(super) const fn new(width: u16, height: u16) -> Self {
        Self { width, height }
    }

    pub(super) fn blocks(self) -> Trial<u32> {
        let across = u32::from(self.width.div_ceil(BLOCK_SIDE));
        let down = u32::from(self.height.div_ceil(BLOCK_SIDE));
        across
            .checked_mul(down)
            .ok_or_else(|| "JPEG block count overflow".into())
    }

    pub(super) fn pixels(self) -> Pixels {
        Pixels(u64::from(self.width) * u64::from(self.height))
    }

    pub(super) fn coefficient_bytes(self) -> Trial<Bytes> {
        // libjxl 0.13.0 reserves 64 int16_t coefficients per greyscale block.
        let block_bytes = u64::try_from(size_of::<[i16; 64]>())?;
        u64::from(self.blocks()?)
            .checked_mul(block_bytes)
            .map(Bytes)
            .ok_or_else(|| "JPEG coefficient budget overflow".into())
    }
}
