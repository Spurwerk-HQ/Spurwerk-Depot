// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Two reads of the same receipt around a simulated interruption.

use std::io::{self, Write};

use super::{
    Bytes, ClassifiedFile, Download, DownloadDecision, GRANTS, REQUEST, RepresentationDigest,
    ResumeRange, SOURCE, StrongTag, api, read,
};

const SAME_LENGTH: Download<'static> = Download {
    tag: StrongTag(3),
    bytes: b"ABCDEF",
    digest: RepresentationDigest([
        0xe9, 0xc0, 0xf8, 0xb5, 0x75, 0xcb, 0xfc, 0xb4, 0x2a, 0xb3, 0xb7, 0x8e, 0xcc, 0x87, 0xef,
        0xa3, 0xb0, 0x11, 0xd9, 0xa5, 0xd1, 0x0b, 0x09, 0xfa, 0x4e, 0x96, 0xf2, 0x40, 0xbf, 0x6a,
        0x82, 0xf5,
    ]),
    ..SOURCE
};
const LONGER: Download<'static> = Download {
    file: ClassifiedFile {
        size: Bytes(8),
        ..SOURCE.file
    },
    tag: StrongTag(1),
    bytes: b"ABCDEFGH",
    digest: RepresentationDigest([
        0x9a, 0xc2, 0x19, 0x7d, 0x92, 0x58, 0x25, 0x7b, 0x1a, 0xe8, 0x46, 0x3e, 0x42, 0x14, 0xe4,
        0xcd, 0x0a, 0x57, 0x8b, 0xc1, 0x51, 0x7f, 0x24, 0x15, 0x92, 0x8b, 0x91, 0xbe, 0x42, 0x83,
        0xfc, 0x48,
    ]),
};

fn record(output: &mut impl Write, bytes: &[u8], digest: RepresentationDigest) -> io::Result<()> {
    output.write_all(bytes)?;
    output.write_all(b":")?;
    for byte in digest.0 {
        write!(output, "{byte:02X}")?;
    }
    Ok(())
}

fn interrupt(output: &mut impl Write, initial: Download<'_>, offset: Bytes) -> io::Result<()> {
    let DownloadDecision::Whole { tag, bytes, digest } =
        api::download(GRANTS, REQUEST, None, |_| Some(initial))
    else {
        panic!("expected the original receipt");
    };
    assert_eq!(
        (tag, bytes, digest),
        (initial.tag, initial.bytes, initial.digest)
    );
    record(output, bytes, digest)?;
    output.write_all(b":")?;

    let reply = read(Some(ResumeRange {
        tag,
        first: offset,
        last: None,
    }));
    let (current, body, hash) = if tag == SOURCE.tag {
        let DownloadDecision::Partial {
            tag,
            bytes,
            digest,
            first,
            last,
            total,
        } = reply
        else {
            panic!("expected only the missing suffix");
        };
        assert_eq!(
            (first, last, total),
            (offset, Bytes(SOURCE.file.size.0 - 1), SOURCE.file.size)
        );
        let start = usize::try_from(first.0).expect("fixture offset");
        assert_eq!(bytes, &SOURCE.bytes[start..]);
        (tag, bytes, digest)
    } else {
        let DownloadDecision::Whole { tag, bytes, digest } = reply else {
            panic!("expected a full replacement");
        };
        assert_eq!(bytes, SOURCE.bytes);
        (tag, bytes, digest)
    };
    assert_eq!((current, hash), (SOURCE.tag, SOURCE.digest));
    record(output, body, hash)
}

#[test]
fn interrupted_reads() -> io::Result<()> {
    let mut output = io::stdout().lock();
    output.write_all(b"recovery-v1 ")?;
    interrupt(&mut output, SOURCE, Bytes(3))?;
    output.write_all(b"|")?;
    interrupt(&mut output, SAME_LENGTH, Bytes(3))?;
    output.write_all(b"|")?;
    interrupt(&mut output, LONGER, Bytes(7))?;
    writeln!(output)
}
