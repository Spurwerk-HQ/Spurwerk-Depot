// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T07 decision sequences for two synthetic grants sharing proof history.

use std::io::{self, Write as _};

use spwk_depot_inventory_policy::api::{
    AccessLifetime, Authority, DeviceClient, DeviceGrant, GrantIssue, Intent, PairingError,
    ProofHistory, ProofRefusal, RecordId, Rotation, Sender, SignerId, VerifiedProof,
};

use super::{ACCESS, CLIENTS, NOW, ONE, TWO, common, proof};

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
        let (grant, latest) = DeviceGrant::issue(
            client,
            authority.binding,
            authority.generation,
            AccessLifetime::MAX,
        );
        Self {
            sender: Sender { client, signer },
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
        match history.dispatch(self.sender, evidence, NOW, || self.apply(action, issue)) {
            Ok(decision) => decision,
            Err(ProofRefusal::Unbound) => 'U',
            Err(ProofRefusal::Repeated) => 'D',
            Err(ProofRefusal::Full) => 'F',
            Err(ProofRefusal::ClockRegression | ProofRefusal::Expired) => {
                panic!("unexpected timing refusal")
            }
            Err(error) => panic!("unexpected proof refusal {error:?}"),
        }
    }

    fn apply(&mut self, action: Action, issue: GrantIssue) -> char {
        let client = self.sender.client;
        match action {
            Action::Read => {
                let read = Intent::Read(RecordId(7));
                match self
                    .grant
                    .inventory(issue, self.authority, NOW, read, || Ok::<_, ()>(()))
                {
                    Ok(()) => 'V',
                    Err(PairingError::Denied) => 'N',
                    Err(PairingError::Operation(())) => panic!("infallible lookup failed"),
                    Err(error) => panic!("unexpected read failure {error:?}"),
                }
            }
            Action::Renew => {
                match self
                    .grant
                    .renew(client, issue, self.authority, NOW, AccessLifetime::MAX)
                {
                    Rotation::Issued(next) => {
                        assert_ne!(self.latest, next);
                        self.latest = next;
                        'T'
                    }
                    Rotation::Revoked => 'X',
                    Rotation::Denied => panic!("matched renewal denied"),
                    other => panic!("unexpected renewal {other:?}"),
                }
            }
            Action::Revoke => {
                self.grant.revoke(client, issue);
                'X'
            }
        }
    }

    fn read(&mut self, history: &mut ProofHistory, id: u32, issue: GrantIssue) -> char {
        self.observe(history, Some(proof(self.sender, id)), Action::Read, issue)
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
    let mut history = ProofHistory::new(capacity);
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
                    for evidence in [
                        None,
                        Some(proof(other, 2)),
                        Some(proof(sender, 1)),
                        Some(proof(sender, 2)),
                    ] {
                        trace.extend(sequence(client, capacity, presented, action, evidence));
                    }
                }
            }
        }
    }
    let available = "UVVVVUVVVVDVVVV";
    let full = "UVVVFUVVVFDVVVF";
    let expected = [
        (
            available,
            ["NDVVV", "XDVNN", "XDVNN", "VDVVV", "TDVNV", "XDVNN"],
        ),
        (full, ["NDVVF", "XDVNF", "XDVNF", "VDVVF", "TDVNF", "XDVNF"]),
    ];
    let mut reference = String::new();
    for (refusals, accepted) in expected {
        for row in accepted {
            reference.push_str(refusals);
            reference.push_str(row);
        }
    }
    assert_eq!(trace, reference.repeat(CLIENTS.len()));
    writeln!(io::stdout().lock(), "binding-v1 {trace}")
}
