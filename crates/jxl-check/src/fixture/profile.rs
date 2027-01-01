// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Synthetic ICC.1:2022 monochrome input profile with a linear response.

use crate::Trial;

const D50: [u32; 3] = [0x0000_f6d6, 0x0001_0000, 0x0000_d32d];
const HEADER: usize = 128;

pub(super) fn append(file: &mut Vec<u8>) -> Trial {
    let mut white = b"XYZ \0\0\0\0".to_vec();
    white.extend(D50.into_iter().flat_map(u32::to_be_bytes));
    let tags = [
        (b"desc", text("Depot linear grey")?),
        (b"cprt", text("Copyright The Spurwerk contributors")?),
        (b"wtpt", white),
        (b"kTRC", b"curv\0\0\0\0\0\0\0\0".to_vec()),
    ];
    let mut directory = u32::try_from(tags.len())?.to_be_bytes().to_vec();
    let data_start = HEADER + directory.len() + 12 * tags.len();
    let mut data = Vec::new();
    for (signature, value) in tags {
        directory.extend(signature);
        directory.extend(u32::try_from(data_start + data.len())?.to_be_bytes());
        directory.extend(u32::try_from(value.len())?.to_be_bytes());
        data.extend(value);
        // ICC.1 section 7.4 excludes alignment padding from each directory entry.
        data.resize(data.len().next_multiple_of(4), 0);
    }
    let size = data_start + data.len();
    let marker = b"ICC_PROFILE\0\x01\x01";
    let length = u16::try_from(2 + marker.len() + size)?;
    file.extend([0xff, 0xe2]);
    file.extend(length.to_be_bytes());
    file.extend(marker);
    file.extend(u32::try_from(size)?.to_be_bytes());
    file.extend([0; 4]);
    file.extend(b"\x04\x40\0\0scnrGRAYXYZ ");
    let created = [2000_u16, 1, 1, 0, 0, 0];
    file.extend(created.into_iter().flat_map(u16::to_be_bytes));
    file.extend(b"acsp\0\0\0\0");
    file.extend(1_u32.to_be_bytes()); // Embedded profile.
    file.extend([0; 8]);
    file.extend(10_u64.to_be_bytes()); // Matte black-and-white medium.
    file.extend(1_u32.to_be_bytes()); // Media-relative colourimetric intent.
    file.extend(D50.into_iter().flat_map(u32::to_be_bytes));
    file.extend([0; 48]); // Unspecified creator, uncomputed profile ID and reserved field.
    file.extend(directory);
    file.extend(data);
    Ok(())
}

fn text(label: &str) -> Trial<Vec<u8>> {
    let mut value = b"mluc\0\0\0\0".to_vec();
    value.extend(1_u32.to_be_bytes());
    value.extend(12_u32.to_be_bytes());
    value.extend(b"enGB");
    value.extend(u32::try_from(label.encode_utf16().count() * 2)?.to_be_bytes());
    value.extend(28_u32.to_be_bytes());
    value.extend(label.encode_utf16().flat_map(u16::to_be_bytes));
    Ok(value)
}

#[cfg(test)]
mod tests {
    use crate::fixture::additional;

    #[test]
    fn profile_is_a_single_app2_and_preserves_every_lettering_coefficient() {
        let cases = additional().unwrap();
        assert_eq!(cases, additional().unwrap());
        let [(_, _), (_, lettering), ("profile", file)] = cases.as_slice() else {
            panic!("expected exactly three cases");
        };
        let start = super::super::JFIF.len();
        assert_eq!(&file[..start], &lettering[..start]);
        let segment = &file[start..];
        assert_eq!(&segment[..2], &[0xff, 0xe2]);
        let end = 2 + usize::from(u16::from_be_bytes([segment[2], segment[3]]));
        assert_eq!(&segment[end..], &lettering[start..]);
        assert_eq!(&segment[4..18], b"ICC_PROFILE\0\x01\x01");
        let profile = &segment[18..end];
        let field = |at| u32::from_be_bytes(profile[at..at + 4].try_into().unwrap());
        assert_eq!(usize::try_from(field(0)).unwrap(), profile.len());
        assert_eq!(&profile[8..24], b"\x04\x40\0\0scnrGRAYXYZ ");
        assert_eq!(&profile[36..40], b"acsp");
        assert_eq!(field(44), 1);
        assert_eq!([field(68), field(72), field(76)], [0xf6d6, 0x10000, 0xd32d]);
        assert_eq!(field(128), 4);
        let mut offset = 180;
        for (index, signature) in [b"desc", b"cprt", b"wtpt", b"kTRC"].iter().enumerate() {
            let at = 132 + 12 * index;
            assert_eq!(&profile[at..at + 4], *signature);
            assert_eq!(usize::try_from(field(at + 4)).unwrap(), offset);
            let end = offset + usize::try_from(field(at + 8)).unwrap();
            let value = &profile[offset..end];
            match *signature {
                b"wtpt" => {
                    assert_eq!(&value[..8], b"XYZ \0\0\0\0");
                    assert_eq!(&value[8..], &profile[68..80]);
                }
                b"kTRC" => assert_eq!(value, b"curv\0\0\0\0\0\0\0\0"),
                _ => {
                    assert_eq!(&value[..4], b"mluc");
                    assert_eq!(&value[16..20], b"enGB");
                    assert_eq!(field(offset + 24), 28);
                    assert_eq!(
                        usize::try_from(field(offset + 20)).unwrap(),
                        value.len() - 28
                    );
                }
            }
            offset = end.next_multiple_of(4);
            assert!(profile[end..offset].iter().all(|&b| b == 0));
        }
        assert_eq!(offset, profile.len());
    }
}
