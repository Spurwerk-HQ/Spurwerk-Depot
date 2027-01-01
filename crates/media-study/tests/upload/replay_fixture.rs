// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Shared creation and replay fixtures for one synthetic document.

use spwk_depot_media_study::api::{
    PieceEnd, UploadDecision, UploadId, UploadOperation, UploadPost, UploadRecord, UploadReplay,
    UploadSubmission,
};

use super::INSPECTED;

pub(super) const RESOURCE: UploadId = UploadId(11);
pub(super) const COMPLETE: &[u8] = b"secret-fixture";

pub(super) fn post() -> UploadPost<'static> {
    UploadPost {
        operation: UploadOperation(10),
        declaration: super::creation::declaration(COMPLETE.len()),
        bytes: COMPLETE,
        end: PieceEnd::Complete,
    }
}

pub(super) fn first(request: UploadPost<'static>) -> (UploadDecision, UploadRecord<'static>) {
    let mut slot = None;
    let UploadSubmission::First(decision) = request
        .submit(super::access(), &mut slot, RESOURCE, |bytes| {
            assert_eq!(bytes, COMPLETE);
            INSPECTED
        })
        .unwrap()
    else {
        panic!("expected first request")
    };
    (decision, slot.expect("accepted creation"))
}

pub(super) fn retry(post: UploadPost<'_>, entry: &UploadRecord<'_>) -> UploadReplay {
    post.replay(super::access, |_| Some(entry))
}
