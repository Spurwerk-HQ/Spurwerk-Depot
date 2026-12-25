// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Joint checks of synthetic device admission, proof reservations and grant collection.

#![cfg(test)]

#[path = "bound_pairing/activity.rs"]
mod activity;
mod common;
#[path = "bound_pairing/confirmation.rs"]
mod confirmation;
#[path = "bound_pairing/nonce_role.rs"]
mod nonce_role;
#[path = "bound_pairing/schedule.rs"]
mod schedule;

use core::num::NonZeroU64;
use core::time::Duration;
use std::io::{self, Write as _};

use spwk_depot_inventory_policy::api::{
    AccessLifetime, Admission, AttemptId, Authority, Decision, DeviceClient, DeviceGrant, Intent,
    KeyStatus, NonceRole, PairingError, PairingPoll, PairingPool, ProofHistory, ProofId,
    ProofRefusal, RecordId, ReservationEpoch, RevocationReply, Rotation, Sender, SignerId,
    VerifiedProof,
};

use crate::common::{ACCESS, LINK};

const EPOCH: ReservationEpoch = ReservationEpoch(1);
const CLIENTS: [DeviceClient; 2] = [DeviceClient::Desktop, DeviceClient::Headless];
const MINUTE: Duration = Duration::from_secs(60);
const POLL: Duration = Duration::from_secs(5);
const STARTS: u32 = 20;
const WAVES: u32 = 5;

fn evidence(client: DeviceClient, number: u32, now: Duration) -> VerifiedProof {
    VerifiedProof {
        sender: Sender {
            client,
            signer: SignerId(1),
        },
        status: KeyStatus::Unpaired,
        id: ProofId(number),
        deadline: NonceRole::Authorisation.until(EPOCH, now + MINUTE),
    }
}

struct Service {
    pool: PairingPool,
    history: ProofHistory,
}

impl Service {
    fn new(capacity: usize) -> Self {
        Self {
            pool: PairingPool::new(LINK.instance),
            history: ProofHistory::new(EPOCH, capacity),
        }
    }

    fn request(&mut self, now: Duration, proof: VerifiedProof) -> Result<Admission, ProofRefusal> {
        self.pool.start_bound(
            now,
            &mut self.history,
            proof,
            LINK.inventory,
            LINK.installation,
            ACCESS.generation,
        )
    }

    fn begin(&mut self, now: Duration, proof: VerifiedProof) -> AttemptId {
        let Ok(Admission::Started(id)) = self.request(now, proof) else {
            panic!("expected start");
        };
        id
    }
}

#[test]
fn refused_starts_leave_no_proof_or_attempt_behind() {
    for client in CLIENTS {
        let mut service = Service::new(1);
        let first = evidence(client, 1, Duration::ZERO);
        service.begin(Duration::ZERO, first);
        assert_eq!(service.request(POLL, first), Err(ProofRefusal::Repeated));
        let next = evidence(client, 2, POLL);
        assert_eq!(
            service.request(POLL, next),
            Err(ProofRefusal::Full(
                NonZeroU64::new(55).expect("remaining lifetime")
            ))
        );
        assert_eq!(service.request(MINUTE, first), Err(ProofRefusal::Expired));
        service.begin(MINUTE, next);

        let mut service = Service::new(100);
        for id in 1..=STARTS {
            let proof = evidence(client, id, Duration::ZERO);
            assert_eq!(
                service.request(
                    Duration::ZERO,
                    VerifiedProof {
                        deadline: NonceRole::Authorisation.until(EPOCH, Duration::ZERO),
                        ..proof
                    }
                ),
                Err(ProofRefusal::Expired)
            );
            service.begin(Duration::ZERO, proof);
            if id < STARTS {
                assert_eq!(
                    service.request(Duration::ZERO, proof),
                    Err(ProofRefusal::Repeated)
                );
            }
        }
        let last = evidence(client, STARTS + 1, POLL);
        let Ok(Admission::RateLimited(delay)) = service.request(POLL, last) else {
            panic!("the minute should be full");
        };
        assert_eq!(delay.get(), 55);
        service.begin(MINUTE, last);
    }
}

#[test]
fn pending_capacity_does_not_consume_a_proof_or_block_collection() {
    for client in CLIENTS {
        let mut service = Service::new(100);
        let first = service.begin(Duration::ZERO, evidence(client, 1, Duration::ZERO));
        for wave in 0..WAVES {
            let now = MINUTE * wave;
            for position in 1..=STARTS {
                let number = wave * STARTS + position;
                if number > 1 {
                    service.begin(now, evidence(client, number, now));
                }
            }
        }
        let now = MINUTE * WAVES;
        let next = evidence(client, 101, now);
        let Ok(Admission::Full(delay)) = service.request(now, next) else {
            panic!("expected full pending pool");
        };
        assert_eq!(delay.get(), 300);
        assert_eq!(service.confirm(now, &first), Decision::Allow);
        let poll = service.pool.poll_bound(
            now,
            &first,
            &mut service.history,
            evidence(client, 102, now),
            |_| ACCESS,
        );
        assert!(matches!(poll, Ok(PairingPoll::Issued { .. })));
        service.begin(now, next);
    }
}

#[test]
fn confirmation_cannot_move_to_another_grant_or_upgrade_an_unbound_attempt() {
    for client in CLIENTS {
        let mut service = Service::new(4);
        let id = service.begin(Duration::ZERO, evidence(client, 1, Duration::ZERO));
        let Admission::Started(legacy) = service.pool.start(
            Duration::ZERO,
            client,
            LINK.inventory,
            LINK.installation,
            ACCESS.generation,
        ) else {
            panic!("legacy start")
        };
        assert_eq!(service.confirm(POLL, &id), Decision::Allow);
        assert_eq!(service.pool.approve(POLL, &legacy, ACCESS), Decision::Allow);
        let proof = evidence(client, 2, POLL);
        let denied = service
            .pool
            .poll_bound(POLL, &legacy, &mut service.history, proof, |_| {
                panic!("unbound upgrade")
            });
        assert_eq!(denied.expect_err("unbound attempt"), ProofRefusal::Unbound);
        let replaced = service
            .pool
            .poll_bound(POLL, &id, &mut service.history, proof, |binding| {
                assert_eq!(binding, LINK);
                Authority {
                    binding: common::other_grant(),
                    ..ACCESS
                }
            });
        assert!(matches!(replaced, Ok(PairingPoll::Refused)));
        assert!(matches!(
            service.pool.poll_bound(
                POLL + POLL,
                &id,
                &mut service.history,
                evidence(client, 3, POLL),
                |_| panic!("retired attempt"),
            ),
            Ok(PairingPoll::Refused)
        ));
        assert_eq!(
            service.request(POLL + POLL, proof),
            Err(ProofRefusal::Repeated)
        );
    }
}

#[test]
fn a_full_history_preserves_the_approved_attempt_until_a_fresh_poll() {
    for client in CLIENTS {
        let mut service = Service::new(1);
        let id = service.begin(Duration::ZERO, evidence(client, 1, Duration::ZERO));
        assert_eq!(service.confirm(POLL, &id), Decision::Allow);
        let refused = service.pool.poll_bound(
            POLL,
            &id,
            &mut service.history,
            evidence(client, 2, POLL),
            |_| panic!("full history"),
        );
        assert_eq!(
            refused.expect_err("full history"),
            ProofRefusal::Full(NonZeroU64::new(55).expect("remaining lifetime"))
        );
        let fresh = service.pool.poll_bound(
            MINUTE,
            &id,
            &mut service.history,
            evidence(client, 3, MINUTE),
            |_| ACCESS,
        );
        assert!(matches!(fresh, Ok(PairingPoll::Issued { .. })));
    }
}

#[test]
fn only_the_initial_sender_can_collect_and_revoke() -> io::Result<()> {
    let mut trace = String::new();
    for client in CLIENTS {
        let mut service = Service::new(8);
        let start = evidence(client, 1, Duration::ZERO);
        let id = service.begin(Duration::ZERO, start);
        assert_eq!(service.confirm(POLL, &id), Decision::Allow);
        assert!(matches!(
            service
                .pool
                .poll(POLL, &id, client, |_| panic!("unbound lookup")),
            PairingPoll::Refused
        ));
        let other = CLIENTS
            .into_iter()
            .find(|&c| c != client)
            .expect("two builds");
        let valid = evidence(client, 2, POLL);
        let foreign = Sender {
            signer: SignerId(2),
            client,
        };
        for (proof, reason, symbol) in [
            (start, ProofRefusal::Repeated, 'D'),
            (evidence(other, 2, POLL), ProofRefusal::Unbound, 'U'),
            (
                VerifiedProof {
                    sender: foreign,
                    ..valid
                },
                ProofRefusal::Unbound,
                'U',
            ),
            (
                VerifiedProof {
                    deadline: NonceRole::Authorisation.until(EPOCH, POLL),
                    ..valid
                },
                ProofRefusal::Expired,
                'E',
            ),
        ] {
            let decision = service
                .pool
                .poll_bound(POLL, &id, &mut service.history, proof, |_| {
                    panic!("invalid proof reached lookup")
                });
            assert_eq!(decision.expect_err("rejected poll"), reason);
            trace.push(symbol);
        }
        let Ok(PairingPoll::Issued { mut grant, issue }) =
            service
                .pool
                .poll_bound(POLL, &id, &mut service.history, valid, |_| ACCESS)
        else {
            panic!("approval or interval lost")
        };
        trace.push('I');
        for (number, sender) in [(3, foreign), (4, start.sender)] {
            let proof = VerifiedProof {
                sender,
                id: ProofId(number),
                status: KeyStatus::Paired,
                ..valid
            };
            let result =
                DeviceGrant::revoke_from_device(&mut service.history, Some(proof), POLL, || {
                    Some((&mut grant, issue))
                });
            assert_eq!(result, Ok(RevocationReply::Empty));
            let read = VerifiedProof {
                deadline: NonceRole::Inventory.until(EPOCH, proof.deadline.end()),
                sender: start.sender,
                id: ProofId(number + 2),
                ..proof
            };
            let visible = grant
                .authenticate_inventory(&mut service.history, Some(read), POLL)
                .unwrap()
                .inventory(issue, ACCESS, Intent::Read(RecordId(1)), || Ok::<_, ()>(()));
            trace.push(if visible.is_ok() { 'V' } else { 'X' });
        }
    }
    assert_eq!(trace, "DUUEIVX".repeat(2));
    writeln!(io::stdout().lock(), "pairing-v3 {trace}")
}

#[test]
fn one_history_spans_late_collection_reads_and_rotation() {
    for client in CLIENTS {
        let mut service = Service::new(8);
        let start = MINUTE * 10;
        let id = service.begin(start, evidence(client, 1, start));
        let collected = start + POLL;
        assert_eq!(service.confirm(collected, &id), Decision::Allow);
        let poll = evidence(client, 2, collected);
        let history = &mut service.history;
        let Ok(PairingPoll::Issued { mut grant, issue }) =
            service
                .pool
                .poll_bound(collected, &id, history, poll, |_| ACCESS)
        else {
            panic!("expected collection");
        };
        let request = |role: NonceRole, id, now| {
            Some(VerifiedProof {
                status: KeyStatus::Paired,
                deadline: role.until(EPOCH, now + MINUTE),
                ..evidence(client, id, now)
            })
        };
        assert_eq!(
            grant
                .authenticate_inventory(
                    history,
                    request(NonceRole::Inventory, 2, collected),
                    collected
                )
                .unwrap_err(),
            ProofRefusal::Repeated
        );
        let end = collected + Duration::from_secs(AccessLifetime::MAX.as_seconds());
        let before = end.checked_sub(Duration::from_nanos(1)).unwrap();
        let read = Intent::Read(RecordId(1));
        let last = grant
            .authenticate_inventory(history, request(NonceRole::Inventory, 3, before), before)
            .unwrap();
        assert_eq!(
            last.inventory(issue, ACCESS, read, || Ok::<_, ()>(())),
            Ok(())
        );
        let expired = grant
            .authenticate_inventory(history, request(NonceRole::Inventory, 4, end), end)
            .unwrap();
        assert_eq!(
            expired.inventory(issue, ACCESS, read, || -> Result<(), ()> {
                panic!("expired read reached storage")
            }),
            Err(PairingError::Denied)
        );
        assert_eq!(
            grant
                .authenticate_renewal(history, request(NonceRole::Authorisation, 4, end), end)
                .unwrap_err(),
            ProofRefusal::Repeated
        );
        let fresh = grant
            .authenticate_renewal(history, request(NonceRole::Authorisation, 5, end), end)
            .unwrap();
        let Rotation::Issued(next) = fresh.renew(issue, ACCESS, AccessLifetime::MAX) else {
            panic!("expired access prevented rotation");
        };
        let renewed = grant
            .authenticate_inventory(history, request(NonceRole::Inventory, 6, end), end)
            .unwrap();
        assert_eq!(
            renewed.inventory(next, ACCESS, read, || Ok::<_, ()>(())),
            Ok(())
        );
    }
}
