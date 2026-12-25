// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Joint decision over synthetic verifier results. No signatures are verified here.

mod checksums;
mod release;
mod tests;

use super::{Inventory, Issue};
use checksums::{Algorithm, Report};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Failure {
    Missing,
    Invalid,
    Unavailable,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum ManifestKey {
    Initial,
    Successor,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum ArtefactKey {
    Initial,
    Successor,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum RekorRoot {
    Pinned,
    Other,
}

#[derive(Clone, Copy)]
struct Trust {
    manifest: ManifestKey,
    artefact: ArtefactKey,
    rekor: RekorRoot,
}

#[derive(Clone, Copy)]
struct Manifest<'payload> {
    signer: ManifestKey,
    inventory: Inventory<'payload>,
}

// Exact byte equality stands in for digest equality within the fixed synthetic inventory.
#[derive(Clone, Copy, Eq, PartialEq)]
struct SyntheticDigest<'payload>(&'payload [u8]);

#[derive(Clone, Copy, Eq, PartialEq)]
struct Signature<'payload> {
    signer: ArtefactKey,
    digest: SyntheticDigest<'payload>,
}

#[derive(Clone, Copy)]
struct RekorEntry<'payload> {
    root: RekorRoot,
    signature: Signature<'payload>,
}

#[derive(Clone, Copy)]
struct Bundle<'payload> {
    name: &'static str,
    signature: Result<Signature<'payload>, Failure>,
    rekor: Result<RekorEntry<'payload>, Failure>,
}

struct ProofSet<'evidence> {
    manifest: Result<Manifest<'evidence>, Failure>,
    bundles: &'evidence [Bundle<'evidence>],
    checksums: [Result<Report<'evidence>, Failure>; 2],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Refusal {
    Manifest(Failure),
    Inventory(Issue),
    Coverage,
    Payload,
    Artefact(Failure),
    Digest,
    ManifestSigner,
    ArtefactSigner,
    Rekor(Failure),
    Root,
    LogBinding,
    Checksum(Algorithm, Failure),
    Listing(Algorithm),
}

impl ProofSet<'_> {
    fn check(&self, delivered: Inventory<'_>, trust: Trust) -> Result<(), Refusal> {
        let manifest = self.manifest.map_err(Refusal::Manifest)?;
        if manifest.signer != trust.manifest {
            return Err(Refusal::ManifestSigner);
        }
        for inventory in [manifest.inventory, delivered] {
            inventory
                .validate_against(release::FILES)
                .map_err(Refusal::Inventory)?;
        }
        if self.bundles.len() != delivered.files.len() {
            return Err(Refusal::Coverage);
        }
        for (file, signed) in delivered.files.iter().zip(manifest.inventory.files) {
            let bundle = self
                .bundles
                .iter()
                .find(|bundle| bundle.name == file.name)
                .ok_or(Refusal::Coverage)?;
            if file.bytes != signed.bytes {
                return Err(Refusal::Payload);
            }
            bundle.check(SyntheticDigest(file.bytes), trust)?;
        }
        checksums::verify(self.checksums, delivered.files)
    }
}

impl Bundle<'_> {
    fn check(&self, digest: SyntheticDigest<'_>, trust: Trust) -> Result<(), Refusal> {
        let signature = self.signature.map_err(Refusal::Artefact)?;
        if signature.signer != trust.artefact {
            return Err(Refusal::ArtefactSigner);
        }
        if signature.digest != digest {
            return Err(Refusal::Digest);
        }
        let entry = self.rekor.map_err(Refusal::Rekor)?;
        if entry.root != trust.rekor {
            return Err(Refusal::Root);
        }
        if entry.signature != signature {
            return Err(Refusal::LogBinding);
        }
        Ok(())
    }
}
