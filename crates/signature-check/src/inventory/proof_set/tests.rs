// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Synthetic results for the manifest and artefact verifiers.

use super::{
    ArtefactKey, Bundle, Failure, Manifest, ManifestKey, ProofSet, Refusal, RekorEntry, RekorRoot,
    Signature, SyntheticDigest, Trust,
};
use crate::inventory::{DEPLOYMENT, Inventory, Issue};

const TRUST: Trust = Trust {
    manifest: ManifestKey::Initial,
    artefact: ArtefactKey::Initial,
    rekor: RekorRoot::Pinned,
};

fn bundle(name: &'static str, signature: Signature<'static>) -> Bundle<'static> {
    Bundle {
        name,
        signature: Ok(signature),
        rekor: Ok(RekorEntry {
            root: RekorRoot::Pinned,
            signature,
        }),
    }
}

fn bundles() -> Vec<Bundle<'static>> {
    Inventory::fixture()
        .files
        .iter()
        .map(|file| {
            bundle(
                file.name,
                Signature {
                    signer: ArtefactKey::Initial,
                    digest: SyntheticDigest(file.bytes),
                },
            )
        })
        .collect()
}

fn proofs<'evidence>(bundles: &'evidence [Bundle<'evidence>]) -> ProofSet<'evidence> {
    ProofSet {
        manifest: Ok(Manifest {
            signer: ManifestKey::Initial,
            inventory: Inventory::fixture(),
        }),
        bundles,
    }
}

#[test]
fn a_manifest_alone_cannot_cover_a_missing_artefact_proof() {
    let inventory = Inventory::fixture();
    for file in inventory.files {
        let mut partial = bundles();
        partial.retain(|bundle| bundle.name != file.name);
        assert_eq!(
            proofs(&partial).check(inventory, TRUST),
            Err(Refusal::Coverage),
            "omitted {}",
            file.name
        );
    }
}

#[test]
fn bundle_order_is_free_but_the_name_set_must_be_exact() {
    let inventory = Inventory::fixture();
    let mut bundles = bundles();
    bundles.reverse();
    assert_eq!(proofs(&bundles).check(inventory, TRUST), Ok(()));
    bundles.push(bundles[0]);
    assert_eq!(
        proofs(&bundles).check(inventory, TRUST),
        Err(Refusal::Coverage)
    );
    bundles.pop().expect("surplus bundle");
    bundles[0] = bundles[1];
    assert_eq!(
        proofs(&bundles).check(inventory, TRUST),
        Err(Refusal::Coverage)
    );
    bundles[0].name = "unexpected";
    assert_eq!(
        proofs(&bundles).check(inventory, TRUST),
        Err(Refusal::Coverage)
    );
}

#[test]
fn neither_proof_can_replace_the_other_when_verification_fails() {
    let inventory = Inventory::fixture();
    for failure in [Failure::Missing, Failure::Invalid, Failure::Unavailable] {
        let mut bundles = bundles();
        let incomplete = ProofSet {
            manifest: Err(failure),
            bundles: &bundles,
        };
        assert_eq!(
            incomplete.check(inventory, TRUST),
            Err(Refusal::Manifest(failure))
        );
        bundles.last_mut().expect("worker arm64 bundle").signature = Err(failure);
        assert_eq!(
            proofs(&bundles).check(inventory, TRUST),
            Err(Refusal::Artefact(failure))
        );
    }
}

#[test]
fn a_signature_for_another_payload_of_equal_length_is_rejected() {
    let mut bundles = bundles();
    let mut archives = bundles
        .iter_mut()
        .filter(|bundle| bundle.name.starts_with("offline-"));
    let first = archives.next().expect("first archive");
    let second = archives.next().expect("second archive");
    assert_eq!(
        first
            .signature
            .expect("first archive signature")
            .digest
            .0
            .len(),
        second
            .signature
            .expect("second archive signature")
            .digest
            .0
            .len()
    );
    first.signature = second.signature;
    first.rekor = second.rekor;
    assert_eq!(
        proofs(&bundles).check(Inventory::fixture(), TRUST),
        Err(Refusal::Digest)
    );
}

#[test]
fn the_manifest_must_match_the_expected_release_and_the_delivered_bytes() {
    let inventory = Inventory::fixture();
    let bundles = bundles();
    let mut evidence = proofs(&bundles);
    let replacement = DEPLOYMENT.replacen("synthetic-v1", "synthetic-v2", 1);
    let changed = inventory
        .with_changed_sbom(replacement.as_bytes())
        .expect("same-length change");
    assert_eq!(
        evidence.check(inventory.with_files(&changed), TRUST),
        Err(Refusal::Payload)
    );
    for (other, reason) in [
        (inventory.changed_version(), Issue::Version),
        (inventory.changed_postgres(), Issue::Postgres),
        (
            inventory.without_last_file().expect("partial inventory"),
            Issue::Missing,
        ),
    ] {
        assert_eq!(
            proofs(&bundles).check(other, TRUST),
            Err(Refusal::Inventory(reason))
        );
        evidence.manifest = Ok(Manifest {
            signer: ManifestKey::Initial,
            inventory: other,
        });
        assert_eq!(
            evidence.check(inventory, TRUST),
            Err(Refusal::Inventory(reason))
        );
    }
}

#[test]
fn each_signer_rotates_independently() {
    let inventory = Inventory::fixture();
    let mut bundles = bundles();
    let rotated = Trust {
        manifest: ManifestKey::Successor,
        ..TRUST
    };
    let mut proofs = proofs(&bundles);
    assert_eq!(
        proofs.check(inventory, rotated),
        Err(Refusal::ManifestSigner)
    );
    let manifest = Ok(Manifest {
        signer: ManifestKey::Successor,
        inventory,
    });
    proofs.manifest = manifest;
    assert_eq!(proofs.check(inventory, TRUST), Err(Refusal::ManifestSigner));
    assert_eq!(proofs.check(inventory, rotated), Ok(()));
    let both = Trust {
        artefact: ArtefactKey::Successor,
        ..rotated
    };
    assert_eq!(proofs.check(inventory, both), Err(Refusal::ArtefactSigner));
    for item in &mut bundles {
        let mut signature = item.signature.expect("valid initial signature");
        signature.signer = ArtefactKey::Successor;
        *item = bundle(item.name, signature);
    }
    let fresh = ProofSet {
        manifest,
        bundles: &bundles,
    };
    assert_eq!(
        fresh.check(inventory, rotated),
        Err(Refusal::ArtefactSigner)
    );
    assert_eq!(fresh.check(inventory, both), Ok(()));
    let last = bundles.last_mut().expect("worker arm64 bundle");
    let mut retired = last.signature.expect("rotated signature");
    retired.signer = ArtefactKey::Initial;
    *last = bundle(last.name, retired);
    let mixed = ProofSet {
        manifest,
        bundles: &bundles,
    };
    assert_eq!(mixed.check(inventory, both), Err(Refusal::ArtefactSigner));
}

#[test]
fn every_bundle_requires_matching_rekor_evidence_under_the_pinned_root() {
    let inventory = Inventory::fixture();
    let mut bundles = bundles();
    let original = bundles[0].rekor.expect("SBOM log entry");
    for failure in [Failure::Missing, Failure::Invalid, Failure::Unavailable] {
        bundles[0].rekor = Err(failure);
        assert_eq!(
            proofs(&bundles).check(inventory, TRUST),
            Err(Refusal::Rekor(failure))
        );
    }
    bundles[0].rekor = Ok(RekorEntry {
        root: RekorRoot::Other,
        ..original
    });
    assert_eq!(proofs(&bundles).check(inventory, TRUST), Err(Refusal::Root));
    let mut unrelated = original;
    unrelated.signature.signer = ArtefactKey::Successor;
    bundles[0].rekor = Ok(unrelated);
    assert_eq!(
        proofs(&bundles).check(inventory, TRUST),
        Err(Refusal::LogBinding)
    );
    bundles[0].rekor = bundles[1].rekor;
    assert_eq!(
        proofs(&bundles).check(inventory, TRUST),
        Err(Refusal::LogBinding)
    );
}
