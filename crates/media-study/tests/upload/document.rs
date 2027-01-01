// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The maximum document transfer and its compact, lossless comparison sample.

use std::io::{self, Write as _};
use std::ops::Range;

use spwk_depot_media_study::api::{
    Inspection, PieceEnd, RepresentationDigest, Upload, UploadAction, UploadDecision,
    UploadDeclaration,
};

use super::{INSPECTED, MIB, access, creation, piece, size, uninspected};

const BLOCKS: u8 = 50;
const INTERRUPTION: u8 = 10;
const DIGEST: RepresentationDigest = RepresentationDigest([
    0x2e, 0xb4, 0xce, 0x44, 0x4b, 0xc9, 0x00, 0xd7, 0x2f, 0x0f, 0xd6, 0x74, 0xde, 0x5a, 0x88, 0x80,
    0x70, 0x9a, 0x9b, 0x40, 0x89, 0xfa, 0xd5, 0xdc, 0x41, 0x91, 0x12, 0x76, 0x96, 0x4b, 0xad, 0x40,
]);

fn markers(file: &[u8]) -> impl Iterator<Item = u8> {
    assert_eq!(file.len(), usize::from(BLOCKS) * MIB);
    file.as_chunks::<MIB>().0.iter().map(|block| {
        let marker = block[0];
        assert!(
            block.iter().all(|byte| *byte == marker),
            "mixed block {marker}"
        );
        marker
    })
}

fn inspect(file: &[u8]) -> Inspection {
    assert!(markers(file).eq(0..BLOCKS), "document order");
    Inspection {
        digest: DIGEST,
        ..INSPECTED
    }
}

fn send_blocks(session: &mut Upload, indices: Range<u8>, block: &mut [u8]) {
    for index in indices {
        let offset = usize::from(index) * MIB;
        block.fill(index);
        let action = piece(offset, block, PieceEnd::More);
        assert_eq!(
            uninspected(session, access(), action),
            UploadDecision::Pending(size(offset + MIB))
        );
    }
}

#[test]
fn resume_after_ten_mebibytes_only_sends_the_missing_suffix() -> io::Result<()> {
    let length = usize::from(BLOCKS) * MIB;
    let declaration = UploadDeclaration {
        digest: DIGEST,
        ..creation::declaration(length)
    };
    let mut session = declaration.begin(access()).expect("permitted document");
    let mut block = vec![0; MIB];
    send_blocks(&mut session, 0..INTERRUPTION, &mut block);

    let UploadDecision::Pending(position) =
        uninspected(&mut session, access(), UploadAction::Offset)
    else {
        panic!("missing offset after interruption")
    };
    let offset = usize::try_from(position.0).expect("document offset");
    assert_eq!(offset, usize::from(INTERRUPTION) * MIB);
    for stale in [offset - 1, offset + 1] {
        assert_eq!(
            uninspected(&mut session, access(), piece(stale, &block, PieceEnd::More)),
            UploadDecision::OffsetMismatch(position)
        );
    }

    let next = u8::try_from(offset / MIB).expect("block index");
    send_blocks(&mut session, next..BLOCKS - 1, &mut block);
    block.fill(BLOCKS - 1);
    let last = piece(length - MIB, &block, PieceEnd::Complete);
    let UploadDecision::Verified(file) = session.apply(access(), last, inspect) else {
        panic!("missing document")
    };
    assert_eq!(
        uninspected(&mut session, access(), last),
        UploadDecision::Closed
    );
    assert_eq!(
        uninspected(&mut session, access(), UploadAction::Offset),
        UploadDecision::Closed
    );
    let mut output = io::stdout().lock();
    write!(output, "document-v1 {offset}:")?;
    for (expected, marker) in (0..BLOCKS).zip(markers(&file)) {
        assert_eq!(marker, expected, "returned document order");
        write!(output, "{marker:02x}")?;
    }
    write!(output, ":")?;
    for byte in declaration.digest.0 {
        write!(output, "{byte:02x}")?;
    }
    writeln!(output)
}
