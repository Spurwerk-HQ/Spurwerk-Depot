// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Ordered T07 device polls with one shared history across both clients.

use core::time::Duration;
use std::io::{self, Write as _};

use spwk_depot_inventory_policy::api::{
    AccessLifetime, Admission, AttemptId, DeviceClient, DeviceGrant, GrantId, InstallationId,
    Intent, InventoryId, KeyStatus, NonceRole, PairingPoll, ProofHistory, ProofId, ProofRefusal,
    ProofWindow, RecordId, ReservationEpoch, Sender, ServiceNonce, SignerId, VerifiedProof,
};

use super::{ACCESS, CLIENTS, LINK, MINUTE, POLL, STARTS, Service, WAVES};

const LIFETIME: Duration = Duration::from_mins(10);
const CAPACITY: usize = 10_000;
const BUSY_AT: Duration = Duration::from_secs(270);
const SPACED: Duration = Duration::from_secs(6);

#[derive(Clone, Copy, Debug)]
enum Order {
    OldestFirst,
    NewestFirst,
}

struct Attempt {
    id: AttemptId,
    marker: char,
    sender: Sender,
    start: Duration,
    last_reply: Duration,
}

fn request(sender: Sender, id: ProofId, issued: Duration, now: Duration) -> VerifiedProof {
    let window = ProofWindow {
        role: NonceRole::Authorisation,
        epoch: ReservationEpoch(1),
        now,
    };
    let nonce = ServiceNonce {
        role: window.role,
        epoch: window.epoch,
        issued,
    };
    VerifiedProof {
        sender,
        status: KeyStatus::Unpaired,
        id,
        deadline: window.deadline(now, Some(nonce)).expect("live nonce"),
    }
}

fn wave(service: &mut Service, number: u32) -> Vec<Attempt> {
    let start = MINUTE * number;
    let mut attempts = Vec::new();
    let base = number * STARTS;
    let pair = u8::try_from(number * 2).expect("five waves");
    for (offset, client) in (0..STARTS).zip(CLIENTS.into_iter().cycle()) {
        let sender = Sender {
            client,
            signer: SignerId(base + offset + 1),
        };
        let proof = request(sender, ProofId(0), start, start);
        let Ok(Admission::Started(id)) = service.pool.start_bound(
            start,
            &mut service.history,
            proof,
            InventoryId(offset / 2),
            InstallationId(base + offset),
            ACCESS.generation,
        ) else {
            panic!("start refused in wave {number} at offset {offset}");
        };
        // One letter per wave and client, in start order.
        let first = match client {
            DeviceClient::Desktop => b'a',
            DeviceClient::Headless => b'b',
            other => panic!("unexpected client {other:?}"),
        };
        attempts.push(Attempt {
            id,
            marker: char::from(first + pair),
            sender,
            start,
            last_reply: start,
        });
    }
    attempts
}

fn existing_pairings_can_read(history: &mut ProofHistory, now: Duration) {
    for (offset, client) in (1..).zip(CLIENTS) {
        let sender = Sender {
            client,
            signer: SignerId(WAVES * STARTS + offset),
        };
        let mut current = ACCESS;
        current.binding.grant = GrantId(LINK.grant.0 + offset);
        let (mut grant, issue) = DeviceGrant::issue_bound(
            sender,
            current.binding,
            current.generation,
            AccessLifetime::MAX,
        );
        let proof = VerifiedProof {
            sender,
            status: KeyStatus::Paired,
            id: ProofId(1),
            deadline: NonceRole::Inventory.until(now + MINUTE),
        };
        let read = grant
            .authenticate_inventory(history, Some(proof), now)
            .expect("unpaired limit must leave paired access available");
        assert_eq!(
            read.inventory(
                issue,
                current,
                Intent::Read(RecordId(1)),
                || Ok::<_, ()>(())
            ),
            Ok(())
        );
    }
}

fn schedule(interval: Duration, order: Order, trace: &mut String) -> usize {
    let mut service = Service::new(CAPACITY);
    let mut attempts = Vec::new();
    let mut pending = 0;
    let mut refused = 0;
    let last = match order {
        Order::OldestFirst => MINUTE * (WAVES - 1),
        Order::NewestFirst => Duration::ZERO,
    };
    let mut wave_number = 0;
    for tick in 0.. {
        let now = interval * tick;
        if now >= MINUTE * (WAVES - 1) + LIFETIME {
            break;
        }
        if wave_number < WAVES && now == MINUTE * wave_number {
            let group = wave(&mut service, wave_number);
            match order {
                Order::OldestFirst => attempts.extend(group),
                Order::NewestFirst => {
                    attempts.splice(..0, group);
                }
            }
            wave_number += 1;
        }
        attempts.retain_mut(|attempt| {
            if now == attempt.start {
                return true;
            }
            if now >= attempt.start + LIFETIME {
                return false;
            }
            let proof = request(attempt.sender, ProofId(tick), attempt.last_reply, now);
            let result =
                service
                    .pool
                    .poll_bound(now, &attempt.id, &mut service.history, proof, |_| {
                        panic!("unapproved attempt reached a grant")
                    });
            match result {
                Ok(PairingPoll::Pending) => {
                    attempt.last_reply = now;
                    pending += 1;
                    trace.push(attempt.marker);
                    true
                }
                Err(ProofRefusal::Full(delay)) => {
                    assert_eq!(interval, POLL);
                    assert_eq!(now, BUSY_AT);
                    assert_eq!(delay.get(), POLL.as_secs());
                    assert_eq!(attempt.start, last);
                    refused += 1;
                    trace.push(attempt.marker.to_ascii_uppercase());
                    false
                }
                other => panic!("unexpected poll at {now:?}: {other:?}"),
            }
        });
        if now == BUSY_AT {
            existing_pairings_can_read(&mut service.history, now);
        }
    }
    assert_eq!(wave_number, WAVES);
    assert_eq!(refused, if interval == POLL { STARTS } else { 0 });
    pending
}

#[test]
fn shared_schedule() -> io::Result<()> {
    let mut trace = String::new();
    for (interval, order, expected) in [
        (POLL, Order::OldestFirst, 9_620),
        (POLL, Order::NewestFirst, 10_580),
        (SPACED, Order::OldestFirst, 9_900),
        (SPACED, Order::NewestFirst, 9_900),
    ] {
        assert_eq!(schedule(interval, order, &mut trace), expected, "{order:?}");
    }
    writeln!(io::stdout().lock(), "capacity-v3 {trace}")
}
