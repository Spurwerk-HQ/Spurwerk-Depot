// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Renewal at the initial and extended inactivity deadlines after late collection.

use core::time::Duration;
use std::io::{self, Write as _};

use spwk_depot_inventory_policy::api::{
    AccessLifetime, Authority, Decision, DeviceClient, DeviceGrant, GrantIssue, GrantRequest,
    Intent, KeyStatus, NonceRole, PairingError, PairingPoll, ProofHistory, ProofRefusal, RecordId,
    Rotation, VerifiedProof,
};

use super::{ACCESS, CLIENTS, EPOCH, POLL, Service, evidence};

const IDLE: Duration = Duration::from_hours(30 * 24);
const SECOND: Duration = Duration::from_secs(1);
const RECORD: RecordId = RecordId(7);
const START: Duration = Duration::from_mins(10);

#[derive(Clone, Copy, Debug)]
enum Activity {
    Manual,
    ScheduledEmpty,
    Failed,
    Suspended,
    Superseded,
    Replay,
    RenewalOnly,
}

fn second_before(deadline: Duration) -> Duration {
    deadline.checked_sub(SECOND).expect("positive deadline")
}

fn paired(role: NonceRole, client: DeviceClient, id: u32, at: Duration) -> VerifiedProof {
    VerifiedProof {
        status: KeyStatus::Paired,
        deadline: role.until(EPOCH, at + super::MINUTE),
        ..evidence(client, id, at)
    }
}

fn observe(client: DeviceClient, action: Activity, probe: Duration) -> char {
    let mut service = Service::new(7);
    let id = service.begin(START, evidence(client, 1, START));
    let collected = START + POLL;
    assert_eq!(service.confirm(collected, &id), Decision::Allow);
    let history = &mut service.history;
    let Ok(PairingPoll::Issued { mut grant, issue }) = service.pool.poll_bound(
        collected,
        &id,
        history,
        evidence(client, 2, collected),
        |_| ACCESS,
    ) else {
        panic!("bound collection refused");
    };
    let read_at = second_before(collected + IDLE);
    let renewal = second_before(read_at);
    let prior = grant
        .authenticate_renewal(
            history,
            Some(paired(NonceRole::Authorisation, client, 3, renewal)),
            renewal,
        )
        .expect("initial proof");
    let Rotation::Issued(previous) = prior.renew(issue, ACCESS, AccessLifetime::MAX) else {
        panic!("initial renewal refused");
    };
    let proof = Some(paired(NonceRole::Authorisation, client, 4, renewal));
    let request = grant
        .authenticate_renewal(history, proof, renewal)
        .expect("replacement proof");
    let Rotation::Issued(current) = request.renew(previous, ACCESS, AccessLifetime::MAX) else {
        panic!("renewal before inactivity deadline refused");
    };
    match action {
        Activity::RenewalOnly => {}
        Activity::Replay => assert_eq!(
            grant
                .authenticate_inventory(
                    history,
                    Some(paired(NonceRole::Inventory, client, 4, renewal)),
                    read_at
                )
                .unwrap_err(),
            ProofRefusal::Repeated
        ),
        Activity::Manual
        | Activity::ScheduledEmpty
        | Activity::Failed
        | Activity::Suspended
        | Activity::Superseded => {
            let request = grant
                .authenticate_inventory(
                    history,
                    Some(paired(NonceRole::Inventory, client, 5, read_at)),
                    read_at,
                )
                .expect("inventory proof");
            action.read(request, previous, current);
        }
    }
    probe_renewal(client, &mut grant, history, current, probe)
}

fn probe_renewal(
    client: DeviceClient,
    grant: &mut DeviceGrant,
    history: &mut ProofHistory,
    current: GrantIssue,
    probe: Duration,
) -> char {
    let request = grant
        .authenticate_renewal(
            history,
            Some(paired(NonceRole::Authorisation, client, 6, probe)),
            probe,
        )
        .expect("probe proof");
    let result = request.renew(current, ACCESS, AccessLifetime::MAX);
    let check = grant
        .authenticate_inventory(
            history,
            Some(paired(NonceRole::Inventory, client, 7, probe)),
            probe,
        )
        .expect("confirmation proof");
    match result {
        Rotation::Issued(next) => {
            assert_eq!(
                check.inventory(next, ACCESS, Intent::Read(RECORD), || Ok::<_, ()>(RECORD)),
                Ok(RECORD)
            );
            'I'
        }
        Rotation::Revoked => {
            assert_eq!(
                check.inventory(
                    current,
                    ACCESS,
                    Intent::Read(RECORD),
                    || -> Result<(), ()> { panic!("retired pairing reached storage") }
                ),
                Err(PairingError::Denied)
            );
            'R'
        }
        Rotation::Denied => panic!("current renewal denied without retirement"),
        other => panic!("unexpected renewal {other:?}"),
    }
}

impl Activity {
    fn read(self, request: GrantRequest<'_>, original: GrantIssue, current: GrantIssue) {
        let read = Intent::Read(RECORD);
        match self {
            Self::Manual => assert_eq!(
                request.inventory(current, ACCESS, read, || Ok::<_, ()>(RECORD)),
                Ok(RECORD)
            ),
            Self::ScheduledEmpty => assert_eq!(
                request.inventory(current, ACCESS, read, || Ok::<_, ()>(None::<RecordId>)),
                Ok(None)
            ),
            Self::Failed => assert_eq!(
                request.inventory(current, ACCESS, read, || Err::<(), _>(())),
                Err(PairingError::Operation(()))
            ),
            Self::Suspended | Self::Superseded => {
                let (issue, authority) = if matches!(self, Self::Suspended) {
                    (
                        current,
                        Authority {
                            member: Decision::Deny,
                            ..ACCESS
                        },
                    )
                } else {
                    (original, ACCESS)
                };
                assert_eq!(
                    request.inventory(issue, authority, read, || -> Result<(), ()> {
                        panic!("refused read reached storage")
                    }),
                    Err(PairingError::Denied)
                );
            }
            Self::Replay | Self::RenewalOnly => panic!("unexpected inventory admission"),
        }
    }
}

#[test]
fn bound_inactivity() -> io::Result<()> {
    let mut trace = String::new();
    let first = START + POLL + IDLE;
    let extended = second_before(first) + IDLE;
    for client in CLIENTS {
        for action in [
            Activity::Manual,
            Activity::ScheduledEmpty,
            Activity::Failed,
            Activity::Suspended,
            Activity::Superseded,
            Activity::Replay,
            Activity::RenewalOnly,
        ] {
            let mut sequence = String::new();
            for deadline in [first, extended] {
                for probe in [second_before(deadline), deadline, deadline + SECOND] {
                    sequence.push(observe(client, action, probe));
                }
            }
            let expected = match action {
                Activity::Manual | Activity::ScheduledEmpty => "IIIIRR",
                Activity::Failed
                | Activity::Suspended
                | Activity::Superseded
                | Activity::Replay
                | Activity::RenewalOnly => "IRRRRR",
            };
            assert_eq!(sequence, expected, "{client:?} {action:?}");
            trace.push_str(&sequence);
        }
    }
    writeln!(io::stdout().lock(), "inactivity-v3 {trace}")
}
