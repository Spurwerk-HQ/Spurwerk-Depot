// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Area averaging for the square RGB8 fixtures.

use std::io;

use super::{CHANNELS, MAX_SIDE};

const THUMBNAIL: usize = 64;

pub(super) fn reduce(pixels: &[u8], side: usize) -> io::Result<Vec<u8>> {
    if !matches!(side, 8 | 256 | MAX_SIDE) || pixels.len() != side * side * CHANNELS {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let width = side.min(THUMBNAIL);
    let scale = side / width;
    let area = u32::try_from(scale * scale).map_err(io::Error::other)?;
    let stride = side * CHANNELS;
    let mut output = Vec::with_capacity(width * width * CHANNELS);
    for band in pixels.chunks_exact(stride * scale) {
        let mut sums = [[0_u32; CHANNELS]; THUMBNAIL];
        for row in band.chunks_exact(stride) {
            for (sum, block) in sums.iter_mut().zip(row.chunks_exact(scale * CHANNELS)) {
                for pixel in block.as_chunks::<CHANNELS>().0 {
                    for (total, sample) in sum.iter_mut().zip(pixel) {
                        *total += u32::from(*sample);
                    }
                }
            }
        }
        for total in sums.iter().take(width).flatten() {
            let average = (total + area / 2) / area;
            output.push(u8::try_from(average).map_err(io::Error::other)?);
        }
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    #[test]
    fn keeps_an_eight_pixel_square_at_original_size() {
        let bytes: Vec<u8> = (0..192).collect();
        assert_eq!(super::reduce(&bytes, 8).unwrap(), bytes);
    }

    #[test]
    fn rounds_each_channel_once_per_block_and_starts_a_fresh_row() {
        let mut bytes = vec![0; 256 * 256 * 3];
        for row in bytes.as_chunks_mut::<{ 256 * 3 }>().0.iter_mut().take(2) {
            for pixel in row.as_chunks_mut::<3>().0.iter_mut().take(4) {
                pixel.copy_from_slice(&[1, 3, 5]);
            }
        }
        let result = super::reduce(&bytes, 256).unwrap();
        assert_eq!(result.len(), 64 * 64 * 3);
        assert_eq!(&result[..3], &[1, 2, 3]);
        assert!(result[3..].iter().all(|v| *v == 0));
    }

    #[test]
    fn refuses_unknown_dimensions_and_wrong_buffer_lengths() {
        for side in [0, 7, 9, usize::MAX] {
            assert!(super::reduce(&[], side).is_err());
        }
        for size in [0, 191, 193] {
            assert!(super::reduce(&vec![0; size], 8).is_err());
        }
    }
}
