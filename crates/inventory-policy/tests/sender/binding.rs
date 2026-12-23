// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T07 decision sequences for two synthetic grants sharing proof history.

use std::io::{self, Write as _};

use spwk_depot_inventory_policy::api::{
    AccessLifetime, Authority, DeviceClient, DeviceGrant, GrantIssue, GrantRequest, Intent,
    PairingError, ProofHistory, ProofRefusal, RecordId, RevocationReply, Rotation, Sender,
    SignerId, VerifiedProof,
};

use super::{ACCESS, CLIENTS, EPOCH, NOW, ONE, TWO, common, inventory_proof, proof};

#[derive(Clone, Copy)]
enum Action {
    Read,
    Renew,
    Revoke,
}

struct Pairing {
    sender: Sender,
    authority: Authority,
    grant: DeviceGrant,
    latest: GrantIssue,
}

impl Pairing {
    fn new(client: DeviceClient, signer: SignerId, authority: Authority) -> Self {
        let sender = Sender { client, signer };
        let (grant, latest) = DeviceGrant::issue_bound(
            sender,
            authority.binding,
            authority.generation,
            AccessLifetime::MAX,
        );
        Self {
            sender,
            authority,
            grant,
            latest,
        }
    }

    fn observe(
        &mut self,
        history: &mut ProofHistory,
        evidence: Option<VerifiedProof>,
        action: Action,
        issue: GrantIssue,
    ) -> char {
        let outcome = match action {
            Action::Revoke => DeviceGrant::revoke_from_device(history, evidence, NOW, || {
                Some((&mut self.grant, issue))
            })
            .map(|reply| match reply {
                RevocationReply::Empty => 'X',
                RevocationReply::InvalidProof => 'B',
                other => panic!("unexpected reply {other:?}"),
            }),
            Action::Read => self
                .grant
                .authenticate_inventory(history, evidence, NOW)
                .map(|request| Self::lookup(request, issue, self.authority)),
            Action::Renew => {
                self.grant
                    .authenticate_renewal(history, evidence, NOW)
                    .map(|request| {
                        Self::rotate(
                            request.renew(issue, self.authority, AccessLifetime::MAX),
                            &mut self.latest,
                        )
                    })
            }
        };
        match outcome {
            Ok(decision) => decision,
            Err(ProofRefusal::Unbound) => 'U',
            Err(ProofRefusal::Repeated) => 'D',
            Err(ProofRefusal::Full(_)) => 'F',
            Err(ProofRefusal::ClockRegression | ProofRefusal::Expired) => {
                panic!("unexpected timing refusal")
            }
            Err(error) => panic!("unexpected proof refusal {error:?}"),
        }
    }

    fn lookup(request: GrantRequest<'_>, issue: GrantIssue, authority: Authority) -> char {
        let read = Intent::Read(RecordId(7));
        match request.inventory(issue, authority, read, || Ok::<_, ()>(())) {
            Ok(()) => 'V',
            Err(PairingError::Denied) => 'N',
            Err(PairingError::Operation(())) => panic!("infallible lookup failed"),
            Err(error) => panic!("unexpected read failure {error:?}"),
        }
    }

    fn rotate(result: Rotation, latest: &mut GrantIssue) -> char {
        match result {
            Rotation::Issued(next) => {
                assert_ne!(*latest, next);
                *latest = next;
                'T'
            }
            Rotation::Revoked => 'X',
            Rotation::Denied => panic!("matched renewal denied"),
            other => panic!("unexpected renewal {other:?}"),
        }
    }

    fn read(&mut self, history: &mut ProofHistory, id: u32, issue: GrantIssue) -> char {
        self.observe(
            history,
            Some(inventory_proof(self.sender, id)),
            Action::Read,
            issue,
        )
    }
}

#[derive(Clone, Copy)]
enum Presented {
    Spent,
    Current,
}

fn sequence(
    client: DeviceClient,
    capacity: usize,
    presented: Presented,
    action: Action,
    evidence: Option<VerifiedProof>,
) -> [char; 5] {
    let mut history = ProofHistory::new(EPOCH, capacity);
    let mut first = Pairing::new(client, ONE, ACCESS);
    let mut second = Pairing::new(
        client,
        TWO,
        Authority {
            binding: common::other_grant(),
            ..ACCESS
        },
    );
    let original = first.latest;
    let initial = Some(proof(first.sender, 1));
    assert_eq!(
        first.observe(&mut history, initial, Action::Renew, original),
        'T'
    );
    let replacement = first.latest;
    let issue = match presented {
        Presented::Spent => original,
        Presented::Current => replacement,
    };
    [
        first.observe(&mut history, evidence, action, issue),
        first.read(&mut history, 2, first.latest),
        second.read(&mut history, 2, second.latest),
        first.read(&mut history, 3, replacement),
        first.read(&mut history, 4, first.latest),
    ]
}

#[test]
fn grant_decisions() -> io::Result<()> {
    let mut trace = String::new();
    for client in CLIENTS {
        let sender = Sender {
            client,
            signer: ONE,
        };
        let other = Sender {
            client,
            signer: TWO,
        };
        for capacity in [5, 4] {
            for presented in [Presented::Spent, Presented::Current] {
                for action in [Action::Read, Action::Renew, Action::Revoke] {
                    let candidate = match action {
                        Action::Read => inventory_proof,
                        Action::Renew | Action::Revoke => proof,
                    };
                    for evidence in [
                        None,
                        Some(candidate(other, 2)),
                        Some(candidate(sender, 1)),
                        Some(candidate(sender, 2)),
                    ] {
                        trace.extend(sequence(client, capacity, presented, action, evidence));
                    }
                }
            }
        }
    }
    let available = "UVVVVUVVVVDVVVV";
    let full = "UVVVFUVVVFDVVVF";
    let mut reference = String::new();
    for (prefix, read, renew, revoke) in [
        (
            available,
            ["NDVVV", "VDVVV"],
            ["XDVNN", "TDVNV"],
            "BVVVVXVDVVBVVVVXDVNN",
        ),
        (
            full,
            ["NDVVF", "VDVVF"],
            ["XDVNF", "TDVNF"],
            "BVVVFXVDVFBVVVFXDVNF",
        ),
    ] {
        for (access, rotation) in read.into_iter().zip(renew) {
            for part in [prefix, access, prefix, rotation, revoke] {
                reference.push_str(part);
            }
        }
    }
    assert_eq!(trace, reference.repeat(CLIENTS.len()));
    writeln!(io::stdout().lock(), "binding-v1 {trace}")
}
