// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Baseline DCT scan for a single row of original five-by-seven glyphs.

use crate::Trial;

use super::{AC_STEP, DC_STEP, Entropy};

const LABEL: [&[u8; 64]; 8] = [
    b".####....#####...####.....###....#####..............#.....###...",
    b".#...#...#.......#...#...#...#.....#...............##....#...#..",
    b".#...#...#.......#...#...#...#.....#..............#.#........#..",
    b".#...#...####....####....#...#.....#.............#..#.......#...",
    b".#...#...#.......#.......#...#.....#.............#####.....#....",
    b".#...#...#.......#.......#...#.....#................#.....#.....",
    b".####....#####...#........###......#................#....#####..",
    b"................................................................",
];

const SCALE: i64 = 4096;

pub(super) fn frame() -> Trial<Vec<u8>> {
    let mut file = Vec::new();
    super::quantisation(&mut file, super::Case::Detail);
    file.extend(b"\xff\xc0\0\x0b\x08\0\x08\0\x40\x01\x01\x11\0");
    huffman(&mut file);
    file.extend(b"\xff\xda\0\x08\x01\x01\0\0\x3f\0");
    let mut bits = Entropy {
        file: &mut file,
        byte: 0,
        used: 0,
    };
    let mut previous = 0;
    for block in 0..8 {
        let dc = coefficient(block, 0, 0, DC_STEP)?;
        amplitude(&mut bits, Prefix::Dc, dc - previous)?;
        previous = dc;
        ac_scan(&mut bits, block)?;
    }
    bits.pad();
    file.extend([0xff, 0xd9]);
    Ok(file)
}

// T.81 A.3.3. Round cos(k × π / 16) to fixed point before transforming.
fn basis(frequency: u8, position: u8) -> Trial<i64> {
    const COS: [i64; 9] = [4096, 4017, 3784, 3406, 2896, 2276, 1567, 799, 0];
    let phase = if frequency == 0 {
        4
    } else {
        (2 * position + 1) * frequency % 32
    };
    let angle = phase.min(32 - phase);
    let offset = usize::from(angle.min(16 - angle));
    let value = *COS.get(offset).ok_or("invalid DCT phase")?;
    Ok(if angle > 8 { -value } else { value })
}

fn coefficient(block: usize, u: u8, v: u8, step: u8) -> Trial<i16> {
    let mut sum = 0;
    for (y, row) in (0..).zip(LABEL) {
        let samples = row.as_chunks::<8>().0.get(block).ok_or("missing glyph")?;
        let vertical = basis(v, y)?;
        for (x, pixel) in (0..).zip(samples) {
            let level = if *pixel == b'#' { -96 } else { 96 };
            sum += level * basis(u, x)? * vertical;
        }
    }
    let divisor = 4 * SCALE * SCALE * i64::from(step);
    Ok(i16::try_from((sum + sum.signum() * divisor / 2) / divisor)?)
}

fn huffman(file: &mut Vec<u8>) {
    // T.81 Annex C. Twelve four-bit DC codes, then 162 eight-bit AC codes.
    file.extend([0xff, 0xc4, 0, 210, 0, 0, 0, 0, 12]);
    file.extend([0; 12]);
    file.extend(0..=11);
    file.push(0x10);
    file.extend([0; 7]);
    file.push(162);
    file.extend([0; 8]);
    file.extend([0, 0xf0]);
    for run in 0..16 {
        file.extend((1..=10).map(|size| run * 16 + size));
    }
}

fn ac_scan(bits: &mut Entropy<'_>, block: usize) -> Trial {
    let mut zeros = 0;
    // T.81 A.3.6. Traverse successive diagonals in alternating directions.
    for sum in 1_u8..=14 {
        for first in sum.saturating_sub(7)..=sum.min(7) {
            let second = sum - first;
            let (u, v) = if sum.is_multiple_of(2) {
                (first, second)
            } else {
                (second, first)
            };
            let value = coefficient(block, u, v, AC_STEP)?;
            if value == 0 {
                zeros += 1;
                continue;
            }
            while zeros >= 16 {
                emit(bits, 1, 8);
                zeros -= 16;
            }
            amplitude(bits, Prefix::Ac(zeros), value)?;
            zeros = 0;
        }
    }
    if zeros != 0 {
        emit(bits, 0, 8);
    }
    Ok(())
}

#[derive(Clone, Copy)]
enum Prefix {
    Dc,
    Ac(u32),
}

fn amplitude(bits: &mut Entropy<'_>, prefix: Prefix, value: i16) -> Trial {
    let magnitude = u32::from(value.unsigned_abs());
    let size = magnitude.bit_width();
    match prefix {
        Prefix::Dc if size <= 11 => emit(bits, size, 4),
        Prefix::Ac(run) if run < 16 && (1..=10).contains(&size) => {
            emit(bits, 1 + run * 10 + size, 8);
        }
        Prefix::Dc | Prefix::Ac(_) => return Err("unsupported JPEG coefficient".into()),
    }
    let code = if value < 0 {
        (1 << size) - 1 - magnitude
    } else {
        magnitude
    };
    emit(bits, code, size);
    Ok(())
}

fn emit(bits: &mut Entropy<'_>, code: u32, length: u32) {
    for shift in (0..length).rev() {
        bits.bit(u8::from((code >> shift) & 1 != 0));
    }
}
