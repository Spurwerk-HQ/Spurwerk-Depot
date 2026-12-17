// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Synthetic greyscale JPEGs for byte-exact reconstruction checks.

/// Builds a fresh copy of each deterministic input, keyed by its file name stem.
pub(super) fn catalogue() -> Vec<(&'static str, Vec<u8>)> {
    [
        ("tiny", Case::Tiny),
        ("dark", Case::Dark),
        ("detail", Case::Detail),
        ("progressive", Case::Progressive),
        ("metadata", Case::Metadata),
        ("trailer", Case::Trailer),
    ]
    .into_iter()
    .map(|(name, case)| (name, jpeg(case)))
    .collect()
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Case {
    Tiny,
    Dark,
    Detail,
    Progressive,
    Metadata,
    Trailer,
}

fn jpeg(case: Case) -> Vec<u8> {
    let side: u16 = if case == Case::Tiny { 8 } else { 256 };
    let mut file = vec![0xff, 0xd8];
    if case == Case::Metadata {
        file.extend(b"\xff\xfe\0\x07Depot");
        // APP1 with a little-endian TIFF directory and one orientation tag (6).
        file.extend(b"\xff\xe1\0\x22Exif\0\0II\x2a\0\x08\0\0\0");
        file.extend(b"\x01\0\x12\x01\x03\0\x01\0\0\0\x06\0\0\0\0\0\0\0");
    }

    // T.81 B.2.4.1. Quantisation steps for the DC and 63 AC coefficients.
    file.extend([0xff, 0xdb, 0, 67, 0, 16]);
    file.extend([2; 63]);
    let frame = if case == Case::Progressive {
        0xc2
    } else {
        0xc0
    };
    file.extend([0xff, frame, 0, 11, 8]);
    file.extend(side.to_be_bytes());
    file.extend(side.to_be_bytes());
    file.extend([1, 1, 0x11, 0]);

    // T.81 Annex C. In both tables 0 means zero difference or end of block.
    // Code 10 introduces a six-bit value, after 15 skipped positions for AC.
    file.extend([0xff, 0xc4, 0, 40]);
    for (table, symbol) in [(0, 6), (0x10, 0xf6)] {
        file.extend([table, 1, 1]);
        file.extend([0; 14]);
        file.extend([0, symbol]);
    }

    let blocks = (side / 8).pow(2);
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
    file
}

fn scan(file: &mut Vec<u8>, case: Case, blocks: u16, first: u8, last: u8) {
    file.extend([0xff, 0xda, 0, 8, 1, 1, 0, first, last, 0]);
    let mut bits = Entropy {
        file,
        byte: 0,
        used: 0,
    };
    for block in 0..blocks {
        if first == 0 {
            if case == Case::Dark && block == 0 {
                bits.coefficient(0x0f);
            } else {
                bits.bit(0);
            }
        }
        if last != 0 {
            if !matches!(case, Case::Tiny | Case::Dark) {
                // Alternate +48 and -48 at zig-zag index 16.
                bits.coefficient(if block.is_multiple_of(2) { 0x30 } else { 0x0f });
            }
            bits.bit(0);
        }
    }
    while bits.used != 0 {
        bits.bit(1);
    }
}

struct Entropy<'a> {
    file: &'a mut Vec<u8>,
    byte: u8,
    used: u8,
}

impl Entropy<'_> {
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
    fn produces_distinct_reproducible_files_and_safe_names() {
        let cases = super::catalogue();
        assert_eq!(cases, super::catalogue());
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
        let files: BTreeMap<_, _> = super::catalogue().into_iter().collect();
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
        let files: BTreeMap<_, _> = super::catalogue().into_iter().collect();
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
}
