// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Retry delays across overlapping proof limits.

use core::time::Duration;

use spwk_depot_inventory_policy::api::{
    KeyStatus, NonceRole, ProofHistory, ProofRefusal, Sender, VerifiedProof,
};

use super::{CLIENTS, EPOCH, NOW, ONE, TWO};

const HALF: u32 = 500;
const TICK: Duration = Duration::from_nanos(1);

fn reserve_group(
    history: &mut ProofHistory,
    sender: Sender,
    first: u32,
    status: KeyStatus,
    lifetime: Duration,
) {
    for id in first..first + HALF {
        let evidence = VerifiedProof {
            status,
            deadline: NonceRole::Authorisation.until(EPOCH, NOW + lifetime),
            ..super::proof(sender, id)
        };
        assert_eq!(
            history.dispatch(NonceRole::Authorisation, sender, Some(evidence), NOW, || ()),
            Ok(())
        );
    }
}

#[test]
fn an_impossible_deadline_cannot_reserve_the_last_slot() {
    for client in CLIENTS {
        let sender = Sender {
            client,
            signer: ONE,
        };
        let maximum = Duration::from_secs(60);
        let last_start = Duration::MAX
            .checked_sub(maximum + TICK)
            .expect("clock range");
        for now in [Duration::ZERO, NOW, last_start] {
            let mut history = ProofHistory::new(EPOCH, 1);
            let fresh = VerifiedProof {
                deadline: NonceRole::Authorisation.until(EPOCH, now + maximum),
                ..super::proof(sender, 1)
            };
            let invalid = VerifiedProof {
                deadline: NonceRole::Authorisation.until(EPOCH, fresh.deadline.end() + TICK),
                ..fresh
            };
            let mut called = false;
            let result =
                history.dispatch(NonceRole::Authorisation, sender, Some(invalid), now, || {
                    called = true;
                });
            assert!(!called, "impossible deadline reached the operation");
            assert_eq!(result, Err(ProofRefusal::InvalidDeadline));
            assert_eq!(
                history.dispatch(NonceRole::Authorisation, sender, Some(fresh), now, || ()),
                Ok(())
            );
        }
    }
}

#[test]
fn wait_for_every_exhausted_budget_before_retrying() {
    let short = Duration::from_secs(2);
    let long = Duration::from_secs(6);
    for client in CLIENTS {
        let sender = Sender {
            client,
            signer: ONE,
        };
        let other = Sender {
            client,
            signer: TWO,
        };
        for (paired, unpaired) in [(short, long), (long, short)] {
            let mut history = ProofHistory::new(EPOCH, 1_500);
            reserve_group(&mut history, sender, 0, KeyStatus::Paired, paired);
            reserve_group(
                &mut history,
                sender,
                HALF,
                KeyStatus::Unpaired,
                long + short,
            );
            reserve_group(&mut history, other, 0, KeyStatus::Unpaired, unpaired);
            let fresh = VerifiedProof {
                status: KeyStatus::Unpaired,
                ..super::proof(sender, 2 * HALF)
            };
            for (elapsed, expected) in [
                (Duration::ZERO, 6),
                (short, 4),
                (short + TICK, 4),
                (long.saturating_sub(TICK), 1),
            ] {
                assert_eq!(
                    history.dispatch(
                        NonceRole::Authorisation,
                        sender,
                        Some(fresh),
                        NOW + elapsed,
                        || panic!("too early")
                    ),
                    Err::<(), _>(super::full(expected))
                );
            }
            assert_eq!(
                history.dispatch(
                    NonceRole::Authorisation,
                    sender,
                    Some(fresh),
                    NOW + long,
                    || ()
                ),
                Ok(())
            );
            assert_eq!(
                history.dispatch(
                    NonceRole::Authorisation,
                    sender,
                    Some(fresh),
                    NOW + long,
                    || ()
                ),
                Err(ProofRefusal::Repeated)
            );
        }
    }
}

#[test]
fn service_delay_uses_the_first_expiry_even_when_inserted_last() {
    for client in CLIENTS {
        let sender = Sender {
            client,
            signer: ONE,
        };
        let mut history = ProofHistory::new(EPOCH, 2);
        let first = super::proof(sender, 1);
        let earlier = VerifiedProof {
            deadline: NonceRole::Authorisation.until(EPOCH, NOW + Duration::from_secs(1) + TICK),
            ..super::proof(sender, 2)
        };
        for request in [first, earlier] {
            assert_eq!(
                history.dispatch(NonceRole::Authorisation, sender, Some(request), NOW, || ()),
                Ok(())
            );
        }
        let fresh = super::proof(sender, 3);
        assert_eq!(
            history.dispatch(NonceRole::Authorisation, sender, Some(fresh), NOW, || ()),
            Err(super::full(2))
        );
        assert_eq!(
            history.dispatch(
                NonceRole::Authorisation,
                sender,
                Some(fresh),
                NOW + TICK,
                || ()
            ),
            Err(super::full(1))
        );
        assert_eq!(
            history.dispatch(
                NonceRole::Authorisation,
                sender,
                Some(fresh),
                earlier.deadline.end(),
                || ()
            ),
            Ok(())
        );
        assert_eq!(
            history.dispatch(
                NonceRole::Authorisation,
                sender,
                Some(first),
                earlier.deadline.end(),
                || ()
            ),
            Err(ProofRefusal::Repeated)
        );
    }
}
