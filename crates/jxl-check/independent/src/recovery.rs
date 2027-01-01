// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Fixed input and output boundaries for synthetic recovery.

use std::io::{self, Read, Write};

const BACKUP_BYTES: usize = 628;
const ORIGINAL_BYTES: usize = 1_896;
// ISO/IEC 18181-2 §9.1. Only a container can carry the reconstruction box.
const SIGNATURE: &[u8] = b"\0\0\0\x0cJXL \r\n\x87\n";

pub(super) fn restore(
    mut backup: impl Read,
    mut output: impl Write,
    decode: impl FnOnce(&[u8]) -> io::Result<Vec<u8>>,
) -> io::Result<()> {
    let mut bytes = [0; BACKUP_BYTES];
    backup.read_exact(&mut bytes)?;
    if backup.read(&mut [0])? != 0 || !bytes.starts_with(SIGNATURE) {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let jpeg = decode(&bytes)?;
    // The Exif identifier follows SOI, APP1 and the two-byte segment length.
    if jpeg.len() != ORIGINAL_BYTES
        || !jpeg.starts_with(b"\xff\xd8\xff\xe1")
        || jpeg.get(6..12) != Some(b"Exif\0\0")
        || !jpeg.ends_with(b"\xff\xd9")
    {
        return Err(io::ErrorKind::InvalidData.into());
    }
    output.write_all(&jpeg)?;
    output.flush()
}

#[cfg(test)]
mod tests {
    use std::io;

    fn backup() -> [u8; 628] {
        let mut bytes = [0; 628];
        bytes[..12].copy_from_slice(b"\0\0\0\x0cJXL \r\n\x87\n");
        bytes
    }

    fn original() -> Vec<u8> {
        let mut bytes = vec![0; 1_896];
        bytes[..4].copy_from_slice(b"\xff\xd8\xff\xe1");
        bytes[6..12].copy_from_slice(b"Exif\0\0");
        bytes[1_894..].copy_from_slice(b"\xff\xd9");
        bytes
    }

    #[test]
    fn streams_only_the_recovered_bytes() {
        let mut output = Vec::new();
        super::restore(backup().as_slice(), &mut output, |input| {
            assert_eq!(input, backup());
            Ok(original())
        })
        .expect("complete recovery");
        assert_eq!(output, original());
    }

    #[test]
    fn rejects_truncated_and_extended_backups_before_decoding() {
        let bytes = backup();
        let mut extra = bytes.to_vec();
        extra.push(0);
        for input in [&bytes[..627], &extra] {
            let mut out = Vec::new();
            assert!(super::restore(input, &mut out, |_| panic!("unexpected decode")).is_err());
            assert_eq!(out.len(), 0);
        }
    }

    #[test]
    fn rejects_raw_codestreams_and_invalid_container_signatures() {
        for prefix in [b"\xff\x0a", b"\xff\xd8", b"\0\x01"] {
            let mut input = backup();
            input[..2].copy_from_slice(prefix);
            let result = super::restore(input.as_slice(), io::sink(), |_| panic!("bad input"));
            assert!(result.is_err());
        }
    }

    #[test]
    fn withholds_recovered_data_of_the_wrong_size() {
        for length in [0, 1_895, 1_897] {
            let mut output = Vec::new();
            let mut jpeg = original();
            jpeg.resize(length, 0);
            let result = super::restore(backup().as_slice(), &mut output, |_| Ok(jpeg));
            assert!(result.is_err());
            assert_eq!(output.len(), 0);
        }
    }

    #[test]
    fn withholds_an_unrecognised_original_even_at_the_right_size() {
        for offset in [0, 3, 6, 1_895] {
            let mut output = Vec::new();
            let mut jpeg = original();
            jpeg[offset] ^= 1;
            let result = super::restore(backup().as_slice(), &mut output, |_| Ok(jpeg));
            assert!(result.is_err());
            assert_eq!(output.len(), 0);
        }
    }

    #[test]
    fn propagates_decoder_failure_without_output() {
        let mut output = Vec::new();
        let error = super::restore(backup().as_slice(), &mut output, |_| {
            Err(io::Error::other("decoder failure"))
        })
        .expect_err("no original");
        assert_eq!(error.kind(), io::ErrorKind::Other);
        assert_eq!(output.len(), 0);
    }

    #[test]
    fn reports_an_incomplete_write_as_a_failure() {
        let mut short = [0; 1_895];
        let error = super::restore(
            backup().as_slice(),
            short.as_mut_slice(),
            |_| Ok(original()),
        )
        .expect_err("short output");
        assert_eq!(error.kind(), io::ErrorKind::WriteZero);
    }
}
