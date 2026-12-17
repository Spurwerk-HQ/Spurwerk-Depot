// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use crate::Trial;
use crate::inventory::{DEPLOYMENT, Inventory, Issue};
use crate::open_ssl::{OpenSsl, Signer, Verification};

#[derive(Clone, Copy)]
struct Evidence<'a> {
    listing: &'a [u8],
    proof: Option<&'a [u8]>,
    inventory: Inventory<'a>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Verdict {
    Accepted,
    MissingProof,
    InvalidSignature,
    InvalidInventory(Issue),
    WrongPayload,
}

impl<'a> Evidence<'a> {
    fn signed(listing: &'a [u8], proof: &'a [u8], inventory: Inventory<'a>) -> Self {
        Self {
            listing,
            proof: Some(proof),
            inventory,
        }
    }

    fn verify(self, tool: &OpenSsl, trusted: Signer) -> Trial<Verdict> {
        let Some(proof) = self.proof else {
            return Ok(Verdict::MissingProof);
        };
        match tool.verify(trusted, self.listing, proof)? {
            Verification::Rejected => return Ok(Verdict::InvalidSignature),
            Verification::Authenticated => {}
        }
        if let Err(issue) = self.inventory.validate() {
            return Ok(Verdict::InvalidInventory(issue));
        }
        if self.inventory.listing(tool)? != self.listing {
            return Ok(Verdict::WrongPayload);
        }
        Ok(Verdict::Accepted)
    }

    fn check(self, tool: &OpenSsl, pin: Signer, name: &str, expected: Verdict) -> Trial {
        let actual = self.verify(tool, pin)?;
        if actual != expected {
            return Err(format!("{name}: expected {expected:?}, got {actual:?}").into());
        }
        Ok(())
    }
}

pub(crate) fn run(tool: &OpenSsl) -> Trial {
    use Signer::{Initial, Successor};
    use Verdict::{Accepted, InvalidInventory, InvalidSignature, MissingProof, WrongPayload};

    tool.check_version()?;
    let fixture = Inventory::fixture();
    let listing = fixture.listing(tool)?;
    let missing = fixture.without_last_file()?;
    let partial = missing.listing(tool)?;
    let wrong_version = fixture.changed_version();
    let newer = wrong_version.listing(tool)?;
    let wrong_database = fixture.changed_postgres();
    let unpinned = wrong_database.listing(tool)?;
    let [first, incomplete, other_version, other_database] =
        tool.sign(Initial, [&listing, &partial, &newer, &unpinned])?;
    let [second] = tool.sign(Successor, [&listing])?;
    let original = Evidence::signed(&listing, &first, fixture);
    let rotated = Evidence::signed(&listing, &second, fixture);
    let modified = [listing.as_slice(), b"\n"].concat();
    let mut damaged = first.clone();
    *damaged.last_mut().ok_or("empty proof")? ^= 1;
    let replacement = DEPLOYMENT.replacen("synthetic-v1", "synthetic-v2", 1);
    let changed = fixture.with_changed_sbom(replacement.as_bytes())?;

    original.check(tool, Initial, "initial signer", Accepted)?;
    Evidence {
        listing: &modified,
        ..original
    }
    .check(tool, Initial, "changed manifest", InvalidSignature)?;
    Evidence {
        proof: Some(&damaged),
        ..original
    }
    .check(tool, Initial, "changed proof", InvalidSignature)?;
    Evidence {
        proof: None,
        ..original
    }
    .check(tool, Initial, "missing proof", MissingProof)?;
    Evidence {
        inventory: missing,
        ..original
    }
    .check(
        tool,
        Initial,
        "missing payload",
        InvalidInventory(Issue::Missing),
    )?;
    Evidence {
        inventory: fixture.with_files(&changed),
        ..original
    }
    .check(
        tool,
        Initial,
        "same-length deployment SBOM change",
        WrongPayload,
    )?;
    Evidence::signed(&newer, &other_version, wrong_version).check(
        tool,
        Initial,
        "signed version",
        InvalidInventory(Issue::Version),
    )?;
    Evidence::signed(&unpinned, &other_database, wrong_database).check(
        tool,
        Initial,
        "signed database",
        InvalidInventory(Issue::Postgres),
    )?;
    Evidence::signed(&partial, &incomplete, missing).check(
        tool,
        Initial,
        "signed omission",
        InvalidInventory(Issue::Missing),
    )?;
    rotated.check(tool, Initial, "unexpected signer", InvalidSignature)?;
    rotated.check(tool, Successor, "rotated signer", Accepted)?;
    original.check(tool, Successor, "retired signer", InvalidSignature)
}
