// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Three-way review of complete synthetic name and note projections.

use core::fmt;

use crate::authority::{Binding, Generation};
use crate::field::{Field, FieldWrite, Intent};
use crate::field_policy::FieldPolicy;
use crate::replay::Revision;
use crate::scope::{Decision, RecordId, RecordKind, RecordRef};

/// A fully visible description. An absent note here means an explicit clear.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Description<'a> {
    /// Validated display name.
    pub name: &'a str,
    /// Optional descriptive text.
    pub notes: Option<&'a str>,
}

impl fmt::Debug for Description<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Description(..)")
    }
}

/// Synthetic local change and its last shared base before a refresh.
#[derive(Clone, Copy, Debug)]
pub struct DescriptionEdit<'a> {
    /// Original pairing.
    pub binding: Binding,
    /// Original restore generation.
    pub generation: Generation,
    /// Described object.
    pub record: RecordId,
    /// Revision at which the base was read.
    pub revision: Revision,
    /// Complete original description.
    pub base: Description<'a>,
    /// Intended values after applying local edits to the base.
    pub local: Description<'a>,
}

/// Current state of the requested object in the trusted grant snapshot.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub enum DescriptionHead<'a> {
    /// Both fields are visible on the active object.
    Present {
        /// Precondition for any new proposal.
        revision: Revision,
        /// Complete current projection.
        values: Description<'a>,
    },
    /// A visible tombstone.
    Archived,
    /// Missing object or incomplete field projection.
    Unavailable,
}

/// Non-empty subset of the two descriptive fields.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum DescriptionFields {
    /// Only the display name.
    Name,
    /// Only the note, including removal.
    Notes,
    /// Both fields together.
    Both,
}

impl DescriptionFields {
    fn select(name: bool, notes: bool) -> Option<Self> {
        match (name, notes) {
            (false, false) => None,
            (true, false) => Some(Self::Name),
            (false, true) => Some(Self::Notes),
            (true, true) => Some(Self::Both),
        }
    }

    fn fields(self) -> &'static [Field] {
        match self {
            Self::Name => &[Field::Name],
            Self::Notes => &[Field::Notes],
            Self::Both => &[Field::Name, Field::Notes],
        }
    }
}

/// Local review result without an operation ID or authority to write.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
#[must_use]
pub enum DescriptionReview {
    /// The original pairing or a required field is no longer authorised.
    Denied,
    /// A complete, consistent comparison is unavailable.
    Unavailable,
    /// An edit targets an archived object.
    ArchiveConflict,
    /// The same fields changed to different values.
    Competing(DescriptionFields),
    /// The proposed combination fails a record constraint.
    InvalidCombination,
    /// There is no outstanding descriptive difference to submit.
    Unchanged,
    /// Reconsider only the named local fields against this observed revision.
    Propose {
        /// Current revision returned by the trusted lookup.
        revision: Revision,
        /// Fields that still differ after comparison.
        fields: DescriptionFields,
    },
}

impl DescriptionEdit<'_> {
    /// Compares the original, local and current descriptions without committing a change.
    /// Resolve the kind and both callbacks from the same trusted snapshot as the policy.
    pub fn review<'snapshot>(
        &self,
        kind: RecordKind,
        policy: &FieldPolicy<'_>,
        lookup: impl FnOnce(RecordId) -> DescriptionHead<'snapshot>,
        validate: impl FnOnce(Description<'_>) -> Decision,
    ) -> DescriptionReview {
        if !kind.permits_generic_write() {
            return DescriptionReview::Denied;
        }
        let name = self.local.name != self.base.name;
        let notes = self.local.notes != self.base.notes;
        let Some(changed) = DescriptionFields::select(name, notes) else {
            return DescriptionReview::Unchanged;
        };
        let target = FieldWrite::Edit(RecordRef {
            kind,
            id: self.record,
        });
        if policy.check(
            self.binding,
            self.generation,
            Intent::Read(self.record),
            DescriptionFields::Both.fields(),
        ) == Decision::Deny
            || policy.write(self.binding, self.generation, target, changed.fields())
                == Decision::Deny
        {
            return DescriptionReview::Denied;
        }
        let (revision, current) = match lookup(self.record) {
            DescriptionHead::Present { revision, values } => (revision, values),
            DescriptionHead::Unavailable => return DescriptionReview::Unavailable,
            DescriptionHead::Archived => return DescriptionReview::ArchiveConflict,
        };
        if revision == self.revision && current != self.base {
            return DescriptionReview::Unavailable;
        }
        let rename = name && self.local.name != current.name;
        let amend = notes && self.local.notes != current.notes;
        if let Some(fields) = DescriptionFields::select(
            rename && current.name != self.base.name,
            amend && current.notes != self.base.notes,
        ) {
            return DescriptionReview::Competing(fields);
        }
        let Some(fields) = DescriptionFields::select(rename, amend) else {
            return DescriptionReview::Unchanged;
        };
        let combined = Description {
            name: if rename {
                self.local.name
            } else {
                current.name
            },
            notes: if amend {
                self.local.notes
            } else {
                current.notes
            },
        };
        match validate(combined) {
            Decision::Allow => DescriptionReview::Propose { revision, fields },
            Decision::Deny => DescriptionReview::InvalidCombination,
        }
    }
}
