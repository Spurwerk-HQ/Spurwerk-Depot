// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Carry a verified nonce between the timing and admission checks.

use core::time::Duration;

use spwk_depot_inventory_policy::api::{
    AccessLifetime, Decision, DeviceGrant, Intent, KeyStatus, NonceRole, PairingPoll, ProofHistory,
    ProofId, ProofRefusal, ProofWindow, RecordId, ReservationEpoch, RevocationReply, Rotation,
    ServiceNonce, VerifiedProof,
};

use super::{ACCESS, CLIENTS, LINK, POLL, Service, evidence};

fn checked(mut proof: VerifiedProof, role: NonceRole, now: Duration) -> VerifiedProof {
    let window = ProofWindow {
        role,
        epoch: ReservationEpoch(1),
        now,
    };
    let nonce = ServiceNonce {
        role,
        epoch: window.epoch,
        issued: now,
    };
    proof.deadline = window.deadline(now, Some(nonce)).expect("live nonce");
    proof
}

#[test]
fn inventory_nonce_cannot_start_a_pairing() {
    for client in CLIENTS {
        let mut service = Service::new(1);
        let proof = checked(evidence(client, 1, POLL), NonceRole::Inventory, POLL);
        assert_eq!(service.request(POLL, proof), Err(ProofRefusal::WrongRole));
        service.begin(POLL, checked(proof, NonceRole::Authorisation, POLL));
    }
}

#[test]
fn wrong_poll_role_leaves_approval_and_reservation_available() {
    for client in CLIENTS {
        let mut service = Service::new(2);
        let id = service.begin(Duration::ZERO, evidence(client, 1, Duration::ZERO));
        assert_eq!(service.confirm(POLL, &id), Decision::Allow);
        let poll = evidence(client, 2, POLL);
        let wrong = checked(poll, NonceRole::Inventory, POLL);
        let result = service
            .pool
            .poll_bound(POLL, &id, &mut service.history, wrong, |_| {
                panic!("wrong poll reached approval")
            });
        assert_eq!(result.unwrap_err(), ProofRefusal::WrongRole);
        assert!(matches!(
            service
                .pool
                .poll_bound(POLL, &id, &mut service.history, poll, |_| ACCESS),
            Ok(PairingPoll::Issued { .. })
        ));
    }
}

#[test]
fn inventory_and_renewal_require_opposite_roles_but_share_replay_history() {
    for client in CLIENTS {
        let mut history = ProofHistory::new(2);
        let proof = VerifiedProof {
            status: KeyStatus::Paired,
            ..evidence(client, 1, POLL)
        };
        let (mut grant, issue) =
            DeviceGrant::issue_bound(proof.sender, LINK, ACCESS.generation, AccessLifetime::MAX);
        let inventory = checked(proof, NonceRole::Inventory, POLL);
        let renewal = checked(proof, NonceRole::Authorisation, POLL);
        assert_eq!(
            grant
                .authenticate_renewal(&mut history, Some(inventory), POLL)
                .unwrap_err(),
            ProofRefusal::WrongRole
        );
        assert_eq!(
            grant
                .authenticate_inventory(&mut history, Some(renewal), POLL)
                .unwrap_err(),
            ProofRefusal::WrongRole
        );
        let read = grant
            .authenticate_inventory(&mut history, Some(inventory), POLL)
            .unwrap();
        assert_eq!(
            read.inventory(issue, ACCESS, Intent::Read(RecordId(1)), || Ok::<_, ()>(())),
            Ok(())
        );
        assert_eq!(
            grant
                .authenticate_renewal(&mut history, Some(renewal), POLL)
                .unwrap_err(),
            ProofRefusal::Repeated
        );
        let fresh = VerifiedProof {
            id: ProofId(2),
            ..renewal
        };
        let request = grant
            .authenticate_renewal(&mut history, Some(fresh), POLL)
            .unwrap();
        assert!(matches!(
            request.renew(issue, ACCESS, AccessLifetime::MAX),
            Rotation::Issued(_)
        ));
    }
}

#[test]
fn wrong_role_cannot_probe_replay_or_capacity() {
    for client in CLIENTS {
        let mut history = ProofHistory::new(1);
        let proof = VerifiedProof {
            status: KeyStatus::Paired,
            ..evidence(client, 1, POLL)
        };
        let (mut grant, _) =
            DeviceGrant::issue_bound(proof.sender, LINK, ACCESS.generation, AccessLifetime::MAX);
        let inventory = checked(proof, NonceRole::Inventory, POLL);
        let _read = grant
            .authenticate_inventory(&mut history, Some(inventory), POLL)
            .expect("reserved inventory read");
        for id in [ProofId(1), ProofId(2)] {
            let wrong = VerifiedProof { id, ..inventory };
            assert_eq!(
                grant
                    .authenticate_renewal(&mut history, Some(wrong), POLL)
                    .unwrap_err(),
                ProofRefusal::WrongRole
            );
        }
    }
}

#[test]
fn inventory_nonce_cannot_reach_revocation_lookup() {
    for client in CLIENTS {
        let mut history = ProofHistory::new(1);
        let proof = evidence(client, 1, POLL);
        let wrong = checked(proof, NonceRole::Inventory, POLL);
        assert_eq!(
            DeviceGrant::revoke_from_device(&mut history, Some(wrong), POLL, || panic!(
                "unexpected lookup"
            )),
            Err(ProofRefusal::WrongRole)
        );
        assert_eq!(
            DeviceGrant::revoke_from_device(&mut history, Some(proof), POLL, || None),
            Ok(RevocationReply::Empty)
        );
    }
}
