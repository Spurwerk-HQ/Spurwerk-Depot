// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Bind one synthetic filesystem to its executable before import.

use std::io::{BufReader, Cursor};

use super::{check_end, matches_binary, require_listing};

const NAME: &str = "spwk-depot-gallery";
const LISTING: &str = "-r-xr-xr-x 0/0 4 1970-01-01 00:00:00 spwk-depot-gallery\n";

#[test]
fn accepts_only_one_read_only_executable_with_the_expected_name_and_length() {
    require_listing(LISTING, NAME, 4).unwrap();
    for listing in [
        String::new(),
        LISTING.repeat(2),
        format!("{LISTING}-r--r--r-- 0/0 4 1970-01-01 00:00:00 extra\n"),
        LISTING.replace(NAME, "spwk-depot-preview-probe"),
        LISTING.replace(NAME, "./spwk-depot-gallery"),
        LISTING.replace("-r-x", "-rwx"),
        LISTING.replace("-r-x", "lr-x"),
        LISTING.replace("0/0", "0/1"),
        LISTING.replace(" 4 ", " 5 "),
    ] {
        assert!(require_listing(&listing, NAME, 4).is_err());
    }
}

#[test]
fn rejects_build_times_even_for_an_identical_payload() {
    for changed in [
        LISTING.replace("1970-01-01", "1970-01-02"),
        LISTING.replace("00:00:00", "00:00:01"),
        LISTING.replace("00:00:00", "00:00"),
    ] {
        assert!(require_listing(&changed, NAME, 4).is_err());
    }
}

#[test]
fn rejects_missing_end_blocks_and_non_zero_padding() {
    const BLOCK: usize = 512;
    for size in [1, BLOCK - 1, BLOCK, BLOCK + 1] {
        let start = BLOCK + size;
        let end = start.next_multiple_of(BLOCK) + 2 * BLOCK;
        let mut archive = vec![0_u8; end];
        archive[..start].fill(42);
        let check = |bytes: &[u8]| check_end(Cursor::new(bytes), u64::try_from(size).unwrap());
        check(&archive).unwrap();
        for length in [end - 2 * BLOCK, end - BLOCK, end - 1] {
            assert!(check(&archive[..length]).is_err());
        }
        for index in [start, end - 2 * BLOCK, end - 1] {
            archive[index] = 1;
            assert!(check(&archive).is_err());
            archive[index] = 0;
        }
        archive.push(0);
        assert!(check(&archive).is_err());
    }
}

#[test]
fn requires_identical_bytes_across_unequal_read_boundaries() {
    let source = b"\x7fELF\0abc";
    let original = || BufReader::with_capacity(2, source.as_slice());
    let payload = |bytes| BufReader::with_capacity(3, bytes);
    matches_binary(original(), payload(source.as_slice())).unwrap();
    for changed in [b"\x7fELF\0ab".as_slice(), b"\x7fELF\0abd", b"\x7fELF\0abcd"] {
        assert!(matches_binary(original(), payload(changed)).is_err());
    }
}
