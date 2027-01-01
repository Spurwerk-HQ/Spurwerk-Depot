// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Ordered renewal decisions for comparison with the two offline client models.

use core::time::Duration;
use std::io::{self, Write as _};

use spwk_depot_inventory_policy::api::{
    AccessLifetime, DeviceClient, DeviceGrant, Intent, KeyStatus, NonceRole, ProofDeadline,
    ProofHistory, ProofId, ProofRefusal, ProofWindow, RecordId, ReservationEpoch, Rotation, Sender,
    ServiceNonce, TimingRefusal, VerifiedProof,
};

use super::{ACCESS, CLIENTS, LINK, ONE, TWO};

const NOW: Duration = Duration::from_secs(600);
const WINDOW: ProofWindow = ProofWindow {
    role: NonceRole::Authorisation,
    epoch: ReservationEpoch(2),
    now: NOW,
};

#[derive(Clone, Copy, Debug)]
enum Request {
    Current,
    LastSecond,
    Stale,
    WrongRole,
    MissingNonce,
    LostHistory,
    Invalid,
    Replay,
    Foreign,
    Busy,
    Spent,
}

impl Request {
    fn proof(self, first: VerifiedProof, deadline: ProofDeadline) -> VerifiedProof {
        let mut candidate = VerifiedProof {
            id: ProofId(2),
            deadline,
            ..first
        };
        if matches!(self, Self::Foreign) {
            candidate.sender.signer = TWO;
        }
        if matches!(self, Self::Replay) {
            candidate.id = first.id;
        }
        candidate
    }

    fn deadline(self, signed: Duration) -> Result<ProofDeadline, TimingRefusal> {
        let mut nonce = ServiceNonce {
            role: WINDOW.role,
            epoch: WINDOW.epoch,
            issued: NOW,
        };
        match self {
            Self::MissingNonce => return WINDOW.deadline(signed, None),
            Self::LastSecond => {
                nonce.issued = NOW.checked_sub(Duration::from_secs(59)).expect("live");
            }
            Self::Stale => nonce.issued = NOW.checked_sub(Duration::from_secs(60)).expect("stale"),
            Self::WrongRole => nonce.role = NonceRole::Inventory,
            Self::LostHistory => nonce.epoch = ReservationEpoch(1),
            Self::Current | Self::Replay | Self::Foreign | Self::Busy | Self::Spent => {}
            Self::Invalid => return Err(TimingRefusal::InvalidProof),
        }
        WINDOW.deadline(signed, Some(nonce))
    }
}

fn observe(client: DeviceClient, request: Request, signed: Duration) -> char {
    let sender = Sender {
        client,
        signer: ONE,
    };
    let (mut grant, initial) =
        DeviceGrant::issue_bound(sender, LINK, ACCESS.generation, AccessLifetime::MAX);
    let mut history = ProofHistory::new(
        WINDOW.epoch,
        if matches!(request, Request::Busy) {
            1
        } else {
            2
        },
    );
    let first = VerifiedProof {
        sender,
        status: KeyStatus::Paired,
        id: ProofId(1),
        deadline: Request::Current.deadline(NOW).expect("initial proof"),
    };
    let rotated = matches!(
        request,
        Request::Invalid | Request::Replay | Request::Foreign | Request::Busy | Request::Spent
    );
    let mut active = initial;
    if rotated {
        let result = grant
            .authenticate_renewal(&mut history, Some(first), NOW)
            .map(|admitted| admitted.renew(initial, ACCESS, AccessLifetime::MAX));
        let Ok(Rotation::Issued(next)) = result else {
            panic!("initial rotation failed");
        };
        active = next;
    }

    let outcome = match request.deadline(signed) {
        Err(TimingRefusal::Challenge) => 'C',
        Err(TimingRefusal::InvalidProof) => 'P',
        Err(reason) => panic!("unexpected timing refusal {reason:?}"),
        Ok(deadline) => {
            let proof = request.proof(first, deadline);
            match grant
                .authenticate_renewal(&mut history, Some(proof), NOW)
                .map(|admitted| admitted.renew(initial, ACCESS, AccessLifetime::MAX))
            {
                Ok(Rotation::Issued(next)) => {
                    active = next;
                    'I'
                }
                Ok(Rotation::Revoked) => 'R',
                Err(ProofRefusal::Repeated) => 'P',
                Err(ProofRefusal::Unbound) => 'G',
                Err(ProofRefusal::Full(delay)) => {
                    assert_eq!(delay.get(), 60);
                    'B'
                }
                other => panic!("unexpected rotation {other:?}"),
            }
        }
    };
    let after_expiry = first.deadline.end();
    let follow_up = |role: NonceRole, id| {
        Some(VerifiedProof {
            id: ProofId(id),
            deadline: role.until(WINDOW.epoch, after_expiry + Duration::from_secs(60)),
            ..first
        })
    };
    if active == initial {
        let Rotation::Issued(next) = grant
            .authenticate_renewal(
                &mut history,
                follow_up(NonceRole::Authorisation, 3),
                after_expiry,
            )
            .expect("fresh renewal")
            .renew(initial, ACCESS, AccessLifetime::MAX)
        else {
            panic!("refusal consumed the original issue for {request:?}");
        };
        active = next;
    }
    let access = grant
        .authenticate_inventory(
            &mut history,
            follow_up(NonceRole::Inventory, 4),
            after_expiry,
        )
        .expect("fresh read")
        .inventory(
            active,
            ACCESS,
            Intent::Read(RecordId(7)),
            || Ok::<_, ()>(()),
        );
    assert_eq!(
        access.is_ok(),
        !matches!(request, Request::Spent),
        "{request:?}"
    );
    outcome
}

#[test]
fn renewal_decisions() -> io::Result<()> {
    let mut trace = String::new();
    let skew = Duration::from_secs(300);
    let outside = skew + Duration::from_secs(1);
    for client in CLIENTS {
        for (request, signed) in [
            (Request::Current, NOW),
            (
                Request::LastSecond,
                NOW.checked_sub(skew).expect("boundary"),
            ),
            (Request::LastSecond, NOW + skew),
            (Request::Stale, NOW),
            (Request::Current, NOW + outside),
            (Request::Current, NOW.checked_sub(outside).expect("outside")),
            (Request::WrongRole, NOW),
            (Request::Invalid, NOW),
            (Request::Replay, NOW),
            (Request::Foreign, NOW),
            (Request::Busy, NOW),
            (Request::Spent, NOW),
            (Request::MissingNonce, NOW),
            (Request::LostHistory, NOW),
        ] {
            trace.push(observe(client, request, signed));
        }
    }
    assert_eq!(trace, "IIICPPCPPGBRCC".repeat(2));
    writeln!(io::stdout().lock(), "renewal-v3 {trace}")
}
