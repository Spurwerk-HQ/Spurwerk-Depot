// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Device revocation responses and recovery through the authenticated owner.

use core::time::Duration;

use spwk_depot_inventory_policy::api::{
    AccessLifetime, Authority, Decision, DeviceGrant, Generation, Intent, NonceRole, ProofHistory,
    RecordId, ReservationEpoch, RevocationReply, Rotation, Sender,
};

use super::{
    ACCESS, CLIENTS, EPOCH, LINK, NOW, ONE, TWO, common, counterpart, inventory_proof, proof,
};

#[test]
fn only_fresh_evidence_from_the_original_pairing_can_revoke() {
    for client in CLIENTS {
        let sender = Sender {
            client,
            signer: ONE,
        };
        let (mut grant, original) =
            DeviceGrant::issue_bound(sender, LINK, ACCESS.generation, AccessLifetime::MAX);
        let mut history = ProofHistory::new(EPOCH, 6);
        let used = Some(proof(sender, 1));
        let Ok(Rotation::Issued(next)) = grant
            .authenticate_renewal(&mut history, used, NOW)
            .map(|request| request.renew(original, ACCESS, AccessLifetime::MAX))
        else {
            panic!("renewal refused");
        };
        let mut expired = proof(sender, 2);
        expired.deadline = NonceRole::Authorisation.until(EPOCH, NOW);
        let mut impossible = proof(sender, 2);
        impossible.deadline = NonceRole::Authorisation.until(EPOCH, Duration::MAX);
        for evidence in [None, Some(expired), Some(impossible), used] {
            assert_eq!(
                DeviceGrant::revoke_from_device(&mut history, evidence, NOW, || panic!(
                    "invalid proof reached lookup"
                )),
                Ok(RevocationReply::InvalidProof)
            );
        }
        let other = Sender {
            signer: TWO,
            ..sender
        };
        let wrong = Sender {
            client: counterpart(client),
            ..sender
        };
        for foreign in [other, wrong] {
            let evidence = Some(proof(foreign, 2));
            assert_eq!(
                DeviceGrant::revoke_from_device(&mut history, evidence, NOW, || Some((
                    &mut grant, next
                ))),
                Ok(RevocationReply::Empty)
            );
        }
        let read = Intent::Read(RecordId(7));
        assert_eq!(
            grant
                .authenticate_inventory(&mut history, Some(inventory_proof(sender, 4)), NOW)
                .unwrap()
                .inventory(next, ACCESS, read, || Ok::<_, ()>(())),
            Ok(())
        );
        let fresh = Some(proof(sender, 3));
        assert_eq!(
            DeviceGrant::revoke_from_device(&mut history, fresh, NOW, || Some((&mut grant, next))),
            Ok(RevocationReply::Empty)
        );
        assert_eq!(
            grant
                .authenticate_renewal(&mut history, Some(proof(sender, 5)), NOW)
                .unwrap()
                .renew(next, ACCESS, AccessLifetime::MAX),
            Rotation::Revoked
        );
    }
}

#[test]
fn the_request_cannot_supply_or_replace_the_recorded_signer() {
    for client in CLIENTS {
        let sender = Sender {
            client,
            signer: ONE,
        };
        let (mut unbound, bare) =
            DeviceGrant::issue(client, LINK, ACCESS.generation, AccessLifetime::MAX);
        let mut history = ProofHistory::new(EPOCH, 3);
        let evidence = Some(proof(sender, 1));
        assert_eq!(
            DeviceGrant::revoke_from_device(&mut history, evidence, NOW, || Some((
                &mut unbound,
                bare
            ))),
            Ok(RevocationReply::Empty)
        );
        assert!(matches!(
            unbound.renew(client, bare, ACCESS, NOW, AccessLifetime::MAX),
            Rotation::Issued(_)
        ));
        let other = Sender {
            signer: TWO,
            ..sender
        };
        let (_, foreign) =
            DeviceGrant::issue_bound(other, LINK, ACCESS.generation, AccessLifetime::MAX);
        let (mut grant, issue) =
            DeviceGrant::issue_bound(sender, LINK, ACCESS.generation, AccessLifetime::MAX);
        let fresh = Some(proof(sender, 2));
        assert_eq!(
            DeviceGrant::revoke_from_device(&mut history, fresh, NOW, || Some((
                &mut grant, foreign
            ))),
            Ok(RevocationReply::Empty)
        );
        assert!(matches!(
            grant
                .authenticate_renewal(&mut history, Some(proof(sender, 3)), NOW)
                .unwrap()
                .renew(issue, ACCESS, AccessLifetime::MAX),
            Rotation::Issued(_)
        ));
    }
}

#[test]
fn unknown_matched_and_retired_issues_share_one_response_and_replay_policy() {
    for client in CLIENTS {
        let sender = Sender {
            client,
            signer: ONE,
        };
        let (mut grant, issue) =
            DeviceGrant::issue_bound(sender, LINK, ACCESS.generation, AccessLifetime::MAX);
        let mut history = ProofHistory::new(EPOCH, 6);
        for id in 1..=3 {
            let evidence = Some(proof(sender, id));
            let reply = DeviceGrant::revoke_from_device(&mut history, evidence, NOW, || {
                (id != 1).then_some((&mut grant, issue))
            });
            assert_eq!(reply, Ok(RevocationReply::Empty));
            assert_eq!(
                DeviceGrant::revoke_from_device(&mut history, evidence, NOW, || panic!(
                    "duplicate reached lookup"
                )),
                Ok(RevocationReply::InvalidProof)
            );
            let visible = grant
                .authenticate_inventory(&mut history, Some(inventory_proof(sender, id + 3)), NOW)
                .unwrap()
                .inventory(issue, ACCESS, Intent::Read(RecordId(7)), || Ok::<_, ()>(()));
            assert_eq!(visible.is_ok(), id == 1);
        }
    }
}

#[test]
fn key_loss_requires_the_authenticated_owner_of_the_same_pairing() {
    for client in CLIENTS {
        let sender = Sender {
            client,
            signer: ONE,
        };
        let (mut grant, issue) =
            DeviceGrant::issue_bound(sender, LINK, ACCESS.generation, AccessLifetime::MAX);
        let disabled = ReservationEpoch(0);
        let mut history = ProofHistory::new(disabled, 0);
        let mut request = proof(sender, 1);
        request.deadline = NonceRole::Authorisation.until(disabled, super::END);
        assert_eq!(
            DeviceGrant::revoke_from_device(&mut history, Some(request), NOW, || panic!(
                "full history reached lookup"
            )),
            Err(super::full(25))
        );
        for invalid in [
            Authority {
                binding: common::other_grant(),
                ..ACCESS
            },
            Authority {
                member: Decision::Deny,
                ..ACCESS
            },
            Authority {
                generation: Generation(7),
                ..ACCESS
            },
        ] {
            assert_eq!(grant.revoke_in_depot(invalid), Decision::Deny);
        }
        let mut available = ProofHistory::new(EPOCH, 2);
        let read = Intent::Read(RecordId(7));
        assert_eq!(
            grant
                .authenticate_inventory(&mut available, Some(inventory_proof(sender, 2)), NOW)
                .unwrap()
                .inventory(issue, ACCESS, read, || Ok::<_, ()>(())),
            Ok(())
        );
        let owner = Authority {
            installation: Decision::Deny,
            ..ACCESS
        };
        assert_eq!(grant.revoke_in_depot(owner), Decision::Allow);
        assert_eq!(
            grant
                .authenticate_renewal(&mut available, Some(proof(sender, 3)), NOW)
                .unwrap()
                .renew(issue, ACCESS, AccessLifetime::MAX),
            Rotation::Revoked
        );
    }
}
