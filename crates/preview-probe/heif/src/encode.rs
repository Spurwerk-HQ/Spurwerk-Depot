// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! In-memory two-tone stills and HEVC grids made from two solid tiles.

use heifer::{EncodeCodec, EncodeOptions, EncodeSpeed};
use heifer_isobmff::HeifFile;
use heifer_isobmff::boxes::HevcConfig;
use heifer_isobmff::writer::{HeifWriter, ImageSpec};

use crate::Trial;
use crate::cases::{Case, DARK, LIGHT, TILE_EDGE};

const FAST: EncodeOptions = EncodeOptions::new()
    .with_speed(EncodeSpeed::Fast)
    .with_max_threads(1);

pub(super) fn generate(case: Case) -> Trial<Vec<u8>> {
    let (width, height) = case.dimensions();
    match case {
        Case::Heic | Case::Avif => {
            let codec = if case == Case::Avif {
                EncodeCodec::Av1
            } else {
                EncodeCodec::Hevc
            };
            let mut rgba = Vec::new();
            for _ in 0..height {
                for column in 0..width {
                    if column < width / 2 {
                        rgba.extend([DARK, DARK, DARK, case.left_alpha()]);
                    } else {
                        rgba.extend([LIGHT, LIGHT, LIGHT, u8::MAX]);
                    }
                }
            }
            Ok(heifer::encode_rgba8(
                width,
                height,
                &rgba,
                &FAST.with_codec(codec),
            )?)
        }
        Case::Grid200 | Case::Grid250 | Case::OverLimit => grid(width, height),
    }
}

struct Tile {
    config: HevcConfig,
    slices: [Vec<u8>; 1],
}

impl Tile {
    fn solid(grey: u8) -> Trial<Self> {
        let rgb = vec![grey; usize::from(TILE_EDGE).pow(2) * 3];
        let bytes = heifer::encode_rgb8(TILE_EDGE.into(), TILE_EDGE.into(), &rgb, &FAST)?;
        let file = HeifFile::parse(&bytes)?;
        let config = file
            .hevc_config(file.primary_id)?
            .ok_or("missing tile configuration")?;
        let data = file.item_data(file.primary_id)?;
        // The fixed encoder writes a single length-prefixed HEVC slice per solid tile.
        let (prefix, slice) = data
            .split_first_chunk::<4>()
            .ok_or("missing slice length")?;
        if config.nal_length_size != 4
            || slice.is_empty()
            || u32::from_be_bytes(*prefix) != u32::try_from(slice.len())?
        {
            return Err("unexpected tile layout".into());
        }
        Ok(Self {
            config: config.clone(),
            slices: [slice.to_vec()],
        })
    }
}

fn hidden(config: HevcConfig, slices: &[Vec<u8>]) -> ImageSpec<'_> {
    let mut spec = ImageSpec::new(TILE_EDGE.into(), TILE_EDGE.into(), config, slices);
    spec.hidden = true;
    spec
}

fn grid(width: u32, height: u32) -> Trial<Vec<u8>> {
    let rows = u16::try_from(height.div_ceil(TILE_EDGE.into()))?;
    let columns = u16::try_from(width.div_ceil(TILE_EDGE.into()))?;
    let dark = Tile::solid(DARK)?;
    let light = Tile::solid(LIGHT)?;
    let left = hidden(dark.config, &dark.slices);
    let right = hidden(light.config, &light.slices);
    let mut writer = HeifWriter::new();
    let mut tiles = Vec::with_capacity(usize::from(rows) * usize::from(columns));
    for _ in 0..rows {
        for column in 0..columns {
            let spec = if column < columns / 2 { &left } else { &right };
            tiles.push(writer.add_image(spec));
        }
    }
    let primary = writer.add_grid(rows, columns, width, height, &tiles, None, None);
    writer.set_primary(primary);
    Ok(writer.finish())
}
