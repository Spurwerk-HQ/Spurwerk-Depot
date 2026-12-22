// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Post-verification decisions for synthetic device and inventory requests.

#![cfg(test)]

#[path = "sender/binding.rs"]
mod binding;
mod common;

use core::time::Duration;

use spwk_depot_inventory_policy::api::{
    AccessLifetime, Authority, Decision, DeviceAttempt, DeviceClient, DeviceGrant, Generation,
    Intent, PairingPoll, ProofHistory, ProofId, ProofRefusal, RecordId, Rotation, Sender, SignerId,
    VerifiedProof,
};

use crate::common::{ACCESS, LINK};

const CLIENTS: [DeviceClient; 2] = [DeviceClient::Desktop, DeviceClient::Headless];
const NOW: Duration = Duration::from_secs(5);
const END: Duration = Duration::from_secs(30);
const ONE: SignerId = SignerId(11);
const TWO: SignerId = SignerId(12);

fn counterpart(client: DeviceClient) -> DeviceClient {
    CLIENTS.into_iter().find(|&c| c != client).unwrap()
}

fn proof(sender: Sender, id: u32) -> VerifiedProof {
    VerifiedProof {
        sender,
        id: ProofId(id),
        valid_until: END,
    }
}

#[test]
fn substitution_cannot_consume_the_confirmed_device_attempt() {
    for client in CLIENTS {
        let sender = Sender {
            client,
            signer: ONE,
        };
        let mut history = ProofHistory::new(1);
        let mut pending = DeviceAttempt::new(
            client,
            LINK.instance,
            LINK.inventory,
            LINK.installation,
            ACCESS.generation,
        );
        assert_eq!(pending.approve(ACCESS, NOW), Decision::Allow);
        let other = Sender {
            signer: TWO,
            ..sender
        };
        let wrong = Sender {
            client: counterpart(client),
            ..sender
        };
        for evidence in [None, Some(proof(other, 1)), Some(proof(wrong, 1))] {
            assert_eq!(
                history.dispatch(sender, evidence, NOW, || panic!(
                    "unbound poll reached approval"
                )),
                Err::<(), _>(ProofRefusal::Unbound)
            );
        }
        let poll = history.dispatch(sender, Some(proof(sender, 1)), NOW, || {
            pending.poll(client, NOW, |_| ACCESS)
        });
        assert!(matches!(poll, Ok(PairingPoll::Issued { .. })));
    }
}

#[test]
fn replay_cannot_revoke_a_fresh_issue_but_a_spent_renewal_can() {
    for client in CLIENTS {
        let sender = Sender {
            client,
            signer: ONE,
        };
        let mut history = ProofHistory::new(4);
        let (mut grant, initial) =
            DeviceGrant::issue(client, LINK, ACCESS.generation, AccessLifetime::MAX);
        let request = proof(sender, 1);
        let renew = |grant: &mut DeviceGrant| {
            grant.renew(client, initial, ACCESS, NOW, AccessLifetime::MAX)
        };
        let Ok(Rotation::Issued(next)) =
            history.dispatch(sender, Some(request), NOW, || renew(&mut grant))
        else {
            panic!("first renewal failed");
        };
        assert_eq!(
            history.dispatch(sender, Some(request), NOW, || renew(&mut grant)),
            Err(ProofRefusal::Repeated)
        );
        let read = |grant: &mut DeviceGrant| {
            grant.inventory(next, ACCESS, NOW, Intent::Read(RecordId(7)), || {
                Ok::<_, ()>(())
            })
        };
        assert_eq!(
            history.dispatch(sender, Some(proof(sender, 2)), NOW, || read(&mut grant)),
            Ok(Ok(()))
        );
        assert_eq!(
            history.dispatch(sender, Some(proof(sender, 3)), NOW, || renew(&mut grant)),
            Ok(Rotation::Revoked)
        );
        assert!(
            history
                .dispatch(sender, Some(proof(sender, 4)), NOW, || read(&mut grant))
                .unwrap()
                .is_err()
        );
    }
}

#[test]
fn only_fresh_evidence_from_the_original_pairing_can_revoke() {
    for client in CLIENTS {
        let sender = Sender {
            client,
            signer: ONE,
        };
        let (mut grant, original) =
            DeviceGrant::issue_bound(sender, LINK, ACCESS.generation, AccessLifetime::MAX);
        let mut history = ProofHistory::new(2);
        let used = Some(proof(sender, 1));
        let Ok(Rotation::Issued(next)) = history.dispatch(sender, used, NOW, || {
            grant.renew(client, original, ACCESS, NOW, AccessLifetime::MAX)
        }) else {
            panic!("renewal refused");
        };
        let mut expired = proof(sender, 2);
        expired.valid_until = NOW;
        let other = Sender {
            signer: TWO,
            ..sender
        };
        let wrong = Sender {
            client: counterpart(client),
            ..sender
        };
        for (evidence, refusal) in [
            (None, ProofRefusal::Unbound),
            (Some(proof(other, 2)), ProofRefusal::Unbound),
            (Some(proof(wrong, 2)), ProofRefusal::Unbound),
            (Some(expired), ProofRefusal::Expired),
            (used, ProofRefusal::Repeated),
        ] {
            assert_eq!(
                grant.revoke_from_device(next, &mut history, evidence, NOW),
                Err(refusal)
            );
        }
        let read = Intent::Read(RecordId(7));
        assert_eq!(
            grant.inventory(next, ACCESS, NOW, read, || Ok::<_, ()>(())),
            Ok(())
        );
        let fresh = Some(proof(sender, 2));
        assert_eq!(
            grant.revoke_from_device(next, &mut history, fresh, NOW),
            Ok(())
        );
        assert_eq!(
            grant.revoke_from_device(next, &mut history, fresh, NOW),
            Err(ProofRefusal::Repeated)
        );
        assert_eq!(
            grant.renew(client, next, ACCESS, NOW, AccessLifetime::MAX),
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
        let mut history = ProofHistory::new(1);
        let evidence = Some(proof(sender, 1));
        assert_eq!(
            unbound.revoke_from_device(bare, &mut history, evidence, NOW),
            Err(ProofRefusal::Unbound)
        );
        let other = Sender {
            signer: TWO,
            ..sender
        };
        let (_, foreign) =
            DeviceGrant::issue_bound(other, LINK, ACCESS.generation, AccessLifetime::MAX);
        let (mut grant, issue) =
            DeviceGrant::issue_bound(sender, LINK, ACCESS.generation, AccessLifetime::MAX);
        assert_eq!(
            grant.revoke_from_device(foreign, &mut history, evidence, NOW),
            Ok(())
        );
        assert_eq!(
            grant.revoke_from_device(issue, &mut history, evidence, NOW),
            Err(ProofRefusal::Repeated)
        );
        assert!(matches!(
            grant.renew(client, issue, ACCESS, NOW, AccessLifetime::MAX),
            Rotation::Issued(_)
        ));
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
        let mut history = ProofHistory::new(0);
        assert_eq!(
            grant.revoke_from_device(issue, &mut history, Some(proof(sender, 1)), NOW),
            Err(ProofRefusal::Full)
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
        let read = Intent::Read(RecordId(7));
        assert_eq!(
            grant.inventory(issue, ACCESS, NOW, read, || Ok::<_, ()>(())),
            Ok(())
        );
        let owner = Authority {
            installation: Decision::Deny,
            ..ACCESS
        };
        assert_eq!(grant.revoke_in_depot(owner), Decision::Allow);
        assert_eq!(
            grant.renew(client, issue, ACCESS, NOW, AccessLifetime::MAX),
            Rotation::Revoked
        );
    }
}

#[test]
fn capacity_never_displaces_live_entries_and_failed_work_still_consumes_a_proof() {
    for client in CLIENTS {
        let mut history = ProofHistory::new(2);
        let a = Sender {
            client,
            signer: ONE,
        };
        let b = Sender {
            client,
            signer: TWO,
        };
        let request = proof(a, 1);
        assert_eq!(
            history.dispatch(a, Some(request), NOW, || Err::<(), _>(Decision::Deny)),
            Ok(Err(Decision::Deny))
        );
        assert_eq!(history.dispatch(b, Some(proof(b, 1)), NOW, || ()), Ok(()));
        assert_eq!(
            history.dispatch(a, Some(proof(a, 2)), NOW, || panic!("full history")),
            Err::<(), _>(ProofRefusal::Full)
        );
        assert_eq!(
            history.dispatch(a, Some(request), NOW, || ()),
            Err(ProofRefusal::Repeated)
        );
        let another = Sender {
            client: counterpart(client),
            ..a
        };
        assert_eq!(
            history.dispatch(another, Some(proof(another, 1)), NOW, || ()),
            Err(ProofRefusal::Repeated)
        );
    }
}

#[test]
fn no_history_capacity_denies_even_the_first_request() {
    let sender = Sender {
        client: DeviceClient::Headless,
        signer: ONE,
    };
    let mut history = ProofHistory::new(0);
    assert_eq!(
        history.dispatch(sender, Some(proof(sender, 1)), NOW, || panic!(
            "storage reached"
        )),
        Err::<(), _>(ProofRefusal::Full)
    );
}

#[test]
fn expiry_frees_only_elapsed_entries_and_clock_regression_cannot_reopen_them() {
    let a = Sender {
        client: DeviceClient::Desktop,
        signer: ONE,
    };
    let mut history = ProofHistory::new(2);
    let expired = proof(a, 1);
    let long = VerifiedProof {
        valid_until: END + NOW,
        ..proof(a, 2)
    };
    let fresh = VerifiedProof {
        id: ProofId(3),
        ..long
    };
    assert_eq!(history.dispatch(a, Some(expired), NOW, || ()), Ok(()));
    assert_eq!(history.dispatch(a, Some(long), NOW, || ()), Ok(()));
    assert_eq!(
        history.dispatch(
            a,
            Some(fresh),
            END.checked_sub(Duration::from_nanos(1)).unwrap(),
            || ()
        ),
        Err(ProofRefusal::Full)
    );
    assert_eq!(
        history.dispatch(a, Some(expired), END, || ()),
        Err(ProofRefusal::Expired)
    );
    assert_eq!(history.dispatch(a, Some(fresh), END, || ()), Ok(()));
    assert_eq!(
        history.dispatch(a, Some(long), END, || ()),
        Err(ProofRefusal::Repeated)
    );
    assert_eq!(
        history.dispatch(a, Some(expired), NOW, || ()),
        Err(ProofRefusal::ClockRegression)
    );
}
