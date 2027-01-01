// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Synthetic JPEGs for byte-exact reconstruction checks.

mod lettering;
mod profile;

use crate::Trial;
use crate::frame::Frame;

const DC_STEP: u8 = 16;
const AC_STEP: u8 = 2;

// T.871. JFIF 1.01, square pixels, no embedded thumbnail.
const JFIF: &[u8] = b"\xff\xd8\xff\xe0\0\x10JFIF\0\x01\x01\0\0\x01\0\x01\0\0";

/// Builds a fresh copy of each deterministic input, keyed by its file name stem.
pub(super) fn catalogue() -> Trial<Vec<(&'static str, Vec<u8>)>> {
    [
        ("tiny", Case::Tiny),
        ("dark", Case::Dark),
        ("detail", Case::Detail),
        ("progressive", Case::Progressive),
        ("metadata", Case::Metadata),
        ("trailer", Case::Trailer),
        ("thumbnail", Case::Thumbnail),
        ("noise", Case::Noise),
    ]
    .into_iter()
    .map(|(name, case)| Ok((name, jpeg(case)?)))
    .collect()
}

/// Returns colour, fine lettering and the same lettering with an embedded ICC profile.
pub(super) fn additional() -> Trial<Vec<(&'static str, Vec<u8>)>> {
    let mut lettering = JFIF.to_vec();
    let mut tagged = JFIF.to_vec();
    profile::append(&mut tagged)?;
    let frame = lettering::frame()?;
    lettering.extend(&frame);
    tagged.extend(frame);
    Ok(vec![
        ("colour", colour()),
        ("lettering", lettering),
        ("profile", tagged),
    ])
}

pub(super) fn tiny() -> Trial<Vec<u8>> {
    jpeg(Case::Tiny)
}

pub(super) fn extended() -> Trial<Vec<u8>> {
    jpeg(Case::Extended)
}

pub(super) fn thumbnail() -> Trial<Vec<u8>> {
    jpeg(Case::Thumbnail)
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Case {
    Tiny,
    Extended,
    Dark,
    Detail,
    Progressive,
    Metadata,
    Trailer,
    Thumbnail,
    Noise,
}

fn jpeg(case: Case) -> Trial<Vec<u8>> {
    let side: u16 = match case {
        Case::Tiny | Case::Extended => 8,
        Case::Noise => 1024,
        Case::Detail
        | Case::Progressive
        | Case::Dark
        | Case::Metadata
        | Case::Trailer
        | Case::Thumbnail => 256,
    };
    image(case, Frame::new(side, side))
}

pub(super) fn flat(frame: Frame) -> Trial<Vec<u8>> {
    image(Case::Tiny, frame)
}

fn image(case: Case, frame: Frame) -> Trial<Vec<u8>> {
    let mut file = vec![0xff, 0xd8];
    if case == Case::Thumbnail {
        append_exif(&mut file, Some(&jpeg(Case::Tiny)?))?;
        append_xmp(&mut file)?;
    } else if case == Case::Metadata {
        file.extend(b"\xff\xfe\0\x07Depot");
        append_exif(&mut file, None)?;
    }

    quantisation(&mut file, case);
    // T.81 B.2.2. Twelve-bit sequential data requires the extended frame header.
    let (marker, precision) = match case {
        Case::Extended => (0xc1, 12),
        Case::Progressive => (0xc2, 8),
        Case::Tiny
        | Case::Dark
        | Case::Detail
        | Case::Metadata
        | Case::Trailer
        | Case::Thumbnail
        | Case::Noise => (0xc0, 8),
    };
    file.extend([0xff, marker, 0, 11, precision]);
    file.extend(frame.height.to_be_bytes());
    file.extend(frame.width.to_be_bytes());
    file.extend([1, 1, 0x11, 0]);

    huffman(&mut file, case);

    let blocks = frame.blocks()?;
    if case == Case::Progressive {
        scan(&mut file, case, blocks, 0, 0);
        scan(&mut file, case, blocks, 1, 63);
    } else {
        scan(&mut file, case, blocks, 0, 63);
    }
    file.extend([0xff, 0xd9]);
    if case == Case::Trailer {
        file.extend(b"Depot\0tail");
    }
    Ok(file)
}

fn quantisation(file: &mut Vec<u8>, case: Case) {
    // T.81 B.2.4.1. Quantisation steps for the DC and 63 AC coefficients.
    file.extend([0xff, 0xdb, 0, 67, 0, DC_STEP]);
    let quantisation = if case == Case::Noise { 1 } else { AC_STEP };
    file.extend([quantisation; 63]);
}

fn huffman(file: &mut Vec<u8>, case: Case) {
    // T.81 Annex C. In both tables 0 means zero difference or end of block.
    // Code 10 introduces a six-bit value. Noise skips no AC coefficients.
    let ac = if case == Case::Noise { 0x06 } else { 0xf6 };
    file.extend([0xff, 0xc4, 0, 40]);
    for (table, symbol) in [(0, 6), (0x10, ac)] {
        file.extend([table, 1, 1]);
        file.extend([0; 14]);
        file.extend([0, symbol]);
    }
}

pub(super) fn colour() -> Vec<u8> {
    let mut file = JFIF.to_vec();
    quantisation(&mut file, Case::Tiny);
    file.extend([0xff, 0xc0, 0, 17, 8, 0, 8, 0, 8, 3]);
    for component in 1..=3 {
        file.extend([component, 0x11, 0]);
    }
    huffman(&mut file, Case::Tiny);
    file.extend([0xff, 0xda, 0, 12, 3, 1, 0, 2, 0, 3, 0, 0, 63, 0]);
    // Interleaved DC values 0, -32 and +32, each followed by end of block.
    file.extend([0x27, 0xd4, 0x0f, 0xff, 0xd9]);
    file
}

fn append_app1(file: &mut Vec<u8>, data: &[u8]) -> Trial {
    file.extend([0xff, 0xe1]);
    // The marker length includes its own two bytes.
    file.extend(u16::try_from(data.len() + 2)?.to_be_bytes());
    file.extend(data);
    Ok(())
}

fn append_exif(file: &mut Vec<u8>, thumbnail: Option<&[u8]>) -> Trial {
    // Little-endian TIFF offsets start at the byte-order mark, after the Exif signature.
    let mut exif = b"Exif\0\0II\x2a\0\x08\0\0\0".to_vec();
    exif.extend(b"\x01\0\x12\x01\x03\0\x01\0\0\0\x06\0\0\0");
    if let Some(tiny) = thumbnail {
        exif.extend(26_u32.to_le_bytes()); // IFD1 follows the orientation directory.
        exif.extend(b"\x03\0\x03\x01\x03\0\x01\0\0\0\x06\0\0\0");
        exif.extend(b"\x01\x02\x04\0\x01\0\0\0");
        exif.extend(68_u32.to_le_bytes()); // Thumbnail follows the three-entry IFD1.
        exif.extend(b"\x02\x02\x04\0\x01\0\0\0");
        exif.extend(u32::try_from(tiny.len())?.to_le_bytes());
        exif.extend([0; 4]);
        exif.extend(tiny);
    } else {
        exif.extend([0; 4]);
    }
    append_app1(file, &exif)
}

fn append_xmp(file: &mut Vec<u8>) -> Trial {
    let xmp = concat!(
        "http://ns.adobe.com/xap/1.0/\0",
        "<x:xmpmeta xmlns:x='adobe:ns:meta/'>",
        "<rdf:RDF xmlns:rdf='http://www.w3.org/1999/02/22-rdf-syntax-ns#'>",
        "<rdf:Description rdf:about='' xmlns:xmp='http://ns.adobe.com/xap/1.0/' ",
        "xmp:CreatorTool='Spurwerk Depot'/></rdf:RDF></x:xmpmeta>"
    );
    append_app1(file, xmp.as_bytes())
}

fn scan(file: &mut Vec<u8>, case: Case, blocks: u32, first: u8, last: u8) {
    file.extend([0xff, 0xda, 0, 8, 1, 1, 0, first, last, 0]);
    let mut bits = Entropy {
        file,
        byte: 0,
        used: 0,
    };
    if case == Case::Noise {
        noise(&mut bits, blocks);
    } else {
        for block in 0..blocks {
            if first == 0 {
                if case == Case::Dark && block == 0 {
                    bits.coefficient(0x0f);
                } else {
                    bits.bit(0);
                }
            }
            if last != 0 {
                if !matches!(case, Case::Tiny | Case::Extended | Case::Dark) {
                    // Alternate +48 and -48 at zig-zag index 16.
                    bits.coefficient(if block.is_multiple_of(2) { 0x30 } else { 0x0f });
                }
                bits.bit(0);
            }
        }
    }
    bits.pad();
}

fn noise(bits: &mut Entropy<'_>, blocks: u32) {
    // Seeded xorshift32 produces reproducible six-bit amplitudes, never secrets.
    let mut state = 0x8123_abcd_u32;
    for _ in 0..blocks {
        bits.bit(0);
        for _ in 0..63 {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            let [high, ..] = state.to_be_bytes();
            bits.coefficient(high >> 2);
        }
    }
}

struct Entropy<'a> {
    file: &'a mut Vec<u8>,
    byte: u8,
    used: u8,
}

impl Entropy<'_> {
    fn pad(&mut self) {
        while self.used != 0 {
            self.bit(1);
        }
    }

    fn coefficient(&mut self, amplitude: u8) {
        let code = 0b1000_0000 | amplitude;
        for shift in (0..8).rev() {
            self.bit((code >> shift) & 1);
        }
    }

    fn bit(&mut self, bit: u8) {
        self.byte = (self.byte << 1) | bit;
        self.used += 1;
        if self.used == 8 {
            self.file.push(self.byte);
            if self.byte == 0xff {
                self.file.push(0);
            }
            self.used = 0;
            self.byte = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    #[test]
    fn supplemental_colour_is_the_preview_input() {
        let cases = super::additional().unwrap();
        assert_eq!(cases[0], ("colour", super::colour()));
    }

    #[test]
    fn lettering_is_a_single_row_of_eight_greyscale_blocks() {
        let files = super::additional().unwrap();
        let (name, image) = &files[1];
        assert_eq!(*name, "lettering");
        assert!(image.starts_with(b"\xff\xd8\xff\xe0\0\x10JFIF\0"));
        assert!(
            image
                .windows(13)
                .any(|s| s == b"\xff\xc0\0\x0b\x08\0\x08\0\x40\x01\x01\x11\0")
        );
        assert!(image.ends_with(b"\xff\xd9"));
    }

    #[test]
    fn produces_distinct_reproducible_files_and_safe_names() {
        let cases = super::catalogue().unwrap();
        assert_eq!(cases, super::catalogue().unwrap());
        for (index, (name, bytes)) in cases.iter().enumerate() {
            assert!(!name.is_empty() && name.bytes().all(|c| c.is_ascii_lowercase()));
            assert!(bytes.starts_with(&[0xff, 0xd8]));
            assert!(bytes.windows(2).any(|marker| marker == [0xff, 0xd9]));
            for (earlier, previous) in &cases[..index] {
                assert_ne!(name, earlier);
                assert_ne!(bytes, previous, "{name}");
            }
        }
    }

    #[test]
    fn preserves_control_bytes_and_varies_only_the_intended_segments() {
        let files: BTreeMap<_, _> = super::catalogue().unwrap().into_iter().collect();
        let detail = &files["detail"];
        assert!(detail.ends_with(&[0xff, 0xd9]));
        assert!(files["trailer"].starts_with(detail));
        assert!(files["metadata"].ends_with(&detail[2..]));
        assert!(files["metadata"].windows(6).any(|part| part == b"Exif\0\0"));
        assert!(
            files["metadata"]
                .windows(2)
                .any(|part| part == [0xff, 0xfe])
        );
    }

    #[test]
    fn packs_greyscale_blocks_and_separates_progressive_bands() {
        let files: BTreeMap<_, _> = super::catalogue().unwrap().into_iter().collect();
        assert!(files["tiny"].ends_with(&[0x3f, 0xff, 0xd9]));
        for (name, size, scans) in [
            ("tiny", 1, 1),
            ("dark", 257, 1),
            ("detail", 1280, 1),
            ("progressive", 1280, 2),
        ] {
            let bytes = &files[name];
            let markers = bytes.windows(2).filter(|m| *m == [0xff, 0xda]).count();
            assert_eq!(markers, scans, "{name}");
            let headers = 2 + 69 + 13 + 42 + (10 * scans) + 2;
            assert_eq!(bytes.len(), headers + size, "{name}");
        }
    }

    #[test]
    fn embedded_thumbnail_is_addressable_and_xmp_is_separate() {
        let files: BTreeMap<_, _> = super::catalogue().unwrap().into_iter().collect();
        let image = &files["thumbnail"];
        assert!(image.starts_with(b"\xff\xd8\xff\xe1"));
        assert_eq!(&image[6..12], b"Exif\0\0");
        let tiff = &image[12..];
        let field = |at| u32::from_le_bytes(tiff[at..at + 4].try_into().unwrap());
        assert_eq!(field(22), 26);
        assert_eq!(field(36), 6);
        let start = usize::try_from(field(48)).unwrap();
        let size = usize::try_from(field(60)).unwrap();
        assert_eq!(&tiff[start..start + size], files["tiny"]);
        let next = 4 + usize::from(u16::from_be_bytes([image[4], image[5]]));
        assert_eq!(next, 12 + start + size);
        assert!(image[next..].starts_with(b"\xff\xe1"));
        assert!(image[next + 4..].starts_with(b"http://ns.adobe.com/xap/1.0/\0"));
        let end = next + 2 + usize::from(u16::from_be_bytes([image[next + 2], image[next + 3]]));
        assert_eq!(&image[end..], &files["detail"][2..]);
    }

    #[test]
    fn noisy_frame_uses_the_full_ac_band_near_the_trial_buffer_limit() {
        let files: BTreeMap<_, _> = super::catalogue().unwrap().into_iter().collect();
        let noise = &files["noise"];
        assert!(
            noise
                .windows(9)
                .any(|s| s == b"\xff\xc0\0\x0b\x08\x04\0\x04\0")
        );
        assert!(noise.windows(3).any(|s| s == b"\x00\x06\xff"));
        let blocks = 128 * 128;
        let entropy_bytes = blocks * (1 + 63 * 8) / 8;
        let headers = 138;
        let stuffing = noise.windows(2).filter(|s| *s == [0xff, 0x00]).count();
        assert_eq!(noise.len(), headers + entropy_bytes + stuffing);
        assert!((1_000_000..=1_048_576).contains(&noise.len()));
    }
}
