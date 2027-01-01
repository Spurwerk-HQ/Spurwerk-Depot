// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Synthetic storage accounting, original retrieval and file transfer decisions.

pub use crate::attempt::{Attempt, Bytes, Outcome};
pub use crate::delivery::{
    Access, AttachmentId, Evidence, Original, Permission, Reference, Route, retrieve,
};
pub use crate::download::{Download, DownloadDecision, ResumeRange, StrongTag, download};
pub use crate::file_transfer::{
    ClassifiedFile, Direction, DocumentCheck, FileCategory, FileFormat, FileGrants, FileTransfer,
    RepresentationDigest, TransferDecision, UploadMedia,
};
pub use crate::record_photos::{PhotoError, PhotoRole, RecordPhotos};
pub use crate::report::{Report, Totals};
pub use crate::resources::{Measurements, Resources};
pub use crate::shared_original::{
    BackupHold, OriginalSnapshot, Reclamation, Recovery, SharedOriginal,
};
pub use crate::study::{FixtureId, InventoryId, Limits, Sample, evaluate};
pub use crate::study_error::StudyError;
pub use crate::uploads::interim::{UploadInterim, UploadVersion};
pub use crate::uploads::replay::{
    UploadKey, UploadOperation, UploadPost, UploadRecord, UploadSubmission,
};
pub use crate::uploads::upload::{
    Inspection, PieceEnd, Upload, UploadAccess, UploadAction, UploadDecision, UploadDeclaration,
    UploadOwner, UploadRefusal,
};
pub use crate::uploads::upload_max_age::UploadMaxAge;
pub use crate::uploads::upload_replay::{UploadId, UploadReplay};
