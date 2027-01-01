// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Serial browser confirmation and device collection with synthetic evidence.

use core::time::Duration;

use spwk_depot_identity_policy::api::{
    AccountId, AddressId, ExistingMethod, IdentityPolicy, LocalAccount, Refused, SessionId,
    SessionLimits,
};
use spwk_depot_inventory_policy::api::{
    self as inventory, Admission, AttemptId, Authority, Binding, Decision, DeviceClient,
    Generation, GrantId, InstallationId, InstanceId, InventoryId, KeyStatus, NonceRole,
    PairingPoll, PairingPool, PairingReview, ProofHistory, ProofId, ReservationEpoch, Sender,
    SignerId, VerifiedProof,
};

const EPOCH: ReservationEpoch = ReservationEpoch(1);
const OWNER: LocalAccount = LocalAccount {
    id: AccountId(1),
    address: AddressId(10),
};
const OTHER: LocalAccount = LocalAccount {
    id: AccountId(2),
    address: AddressId(20),
};
const CLIENTS: [DeviceClient; 2] = [DeviceClient::Desktop, DeviceClient::Headless];
const REVIEW: Duration = Duration::from_secs(1);
const DECIDE: Duration = Duration::from_secs(4);
const IDLE: Duration = Duration::from_secs(5);
const POLL: Duration = Duration::from_secs(6);
const REQUEST: Binding = Binding {
    instance: InstanceId(1),
    inventory: InventoryId(8),
    account: inventory::AccountId(OWNER.id.0),
    installation: InstallationId(3),
    grant: GrantId(7),
};
const GENERATION: Generation = Generation(1);

fn rights(account: AccountId, member: Decision) -> Authority {
    Authority {
        binding: Binding {
            account: inventory::AccountId(account.0),
            ..REQUEST
        },
        generation: GENERATION,
        member,
        installation: Decision::Allow,
    }
}

fn proof(client: DeviceClient, id: ProofId) -> VerifiedProof {
    VerifiedProof {
        sender: Sender {
            client,
            signer: SignerId(1),
        },
        status: KeyStatus::Unpaired,
        id,
        deadline: NonceRole::Authorisation.until(EPOCH, Duration::from_mins(1)),
    }
}

struct Trial {
    accounts: IdentityPolicy,
    pool: PairingPool,
    history: ProofHistory,
    client: DeviceClient,
}

impl Trial {
    fn start(client: DeviceClient) -> (Self, AttemptId) {
        let mut pool = PairingPool::new(REQUEST.instance);
        let mut history = ProofHistory::new(EPOCH, 2);
        let Ok(Admission::Started(id)) = pool.start_bound(
            Duration::ZERO,
            &mut history,
            proof(client, ProofId(1)),
            REQUEST.inventory,
            REQUEST.installation,
            GENERATION,
        ) else {
            panic!("expected a pending attempt");
        };
        let trial = Self {
            accounts: IdentityPolicy::new(&[], &[OWNER, OTHER]).expect("two distinct accounts"),
            pool,
            history,
            client,
        };
        (trial, id)
    }

    fn login(
        &mut self,
        user: LocalAccount,
        previous: Option<&SessionId>,
        at: Duration,
    ) -> SessionId {
        let limits = SessionLimits::new(IDLE, Duration::from_mins(1)).expect("short test windows");
        self.accounts
            .start_session(ExistingMethod::Local(user.id), previous, at, limits)
            .expect("verified sign-in")
    }

    fn review<'a>(&mut self, session: &SessionId, id: &'a AttemptId) -> PairingReview<'a> {
        self.accounts
            .confirm_action(session, REVIEW, |account| {
                self.pool
                    .review_bound(
                        REVIEW,
                        inventory::AccountId(account.0),
                        || Some(id),
                        |inventory, installation| {
                            assert_eq!(inventory, REQUEST.inventory);
                            assert_eq!(installation, REQUEST.installation);
                            rights(account, Decision::Allow)
                        },
                    )
                    .ok_or(Refused)
            })
            .expect("matched code and current access")
    }

    fn approve(
        &mut self,
        session: &SessionId,
        review: PairingReview<'_>,
        now: Duration,
        permission: impl FnOnce(AccountId) -> Decision,
    ) -> Result<(), Refused> {
        self.accounts.confirm_action(session, now, |account| {
            let current = rights(account, permission(account));
            (review.approve(&mut self.pool, now, current) == Decision::Allow)
                .then_some(())
                .ok_or(Refused)
        })
    }

    fn poll(&mut self, id: &AttemptId) -> PairingPoll {
        self.pool
            .poll_bound(
                POLL,
                id,
                &mut self.history,
                proof(self.client, ProofId(2)),
                |target| {
                    assert_eq!(target, REQUEST);
                    rights(OWNER.id, Decision::Allow)
                },
            )
            .expect("fresh proof")
    }
}

#[test]
fn approved_device_can_collect_after_browser_logout() {
    for client in CLIENTS {
        let (mut trial, id) = Trial::start(client);
        let session = trial.login(OWNER, None, Duration::ZERO);
        let review = trial.review(&session, &id);
        assert_eq!(review.client(), client);
        assert_eq!(
            trial.approve(&session, review, DECIDE, |_| Decision::Allow),
            Ok(())
        );
        assert_eq!(trial.accounts.session_account(&session, POLL), Ok(OWNER.id));
        trial.accounts.end_session(&session);
        assert!(matches!(trial.poll(&id), PairingPoll::Issued { .. }));
    }
}

#[test]
fn retired_sessions_stop_before_the_permission_lookup() {
    for client in CLIENTS {
        for retire in [
            |accounts: &mut IdentityPolicy, id: &SessionId| accounts.end_session(id),
            |accounts: &mut IdentityPolicy, id: &SessionId| {
                accounts
                    .rotate_session(id, DECIDE)
                    .expect("privilege change");
            },
            |accounts: &mut IdentityPolicy, _: &SessionId| {
                accounts
                    .suspend(OWNER.id, &[OTHER.id], |_, _| Ok(()))
                    .expect("another active administrator");
            },
            |accounts: &mut IdentityPolicy, _: &SessionId| accounts.invalidate_on_restore(),
        ] {
            let (mut trial, id) = Trial::start(client);
            let session = trial.login(OWNER, None, Duration::ZERO);
            let review = trial.review(&session, &id);
            retire(&mut trial.accounts, &session);
            assert_eq!(
                trial.approve(&session, review, DECIDE, |_| panic!("unexpected lookup")),
                Err(Refused)
            );
            assert!(matches!(trial.poll(&id), PairingPoll::Pending));
        }
    }
}

#[test]
fn another_account_cannot_submit_the_previewed_approval() {
    for client in CLIENTS {
        let (mut trial, id) = Trial::start(client);
        let session = trial.login(OWNER, None, Duration::ZERO);
        let review = trial.review(&session, &id);
        let replacement = trial.login(OTHER, Some(&session), DECIDE);
        assert_eq!(
            trial.approve(&replacement, review, DECIDE, |account| {
                assert_eq!(account, OTHER.id);
                Decision::Allow
            }),
            Err(Refused)
        );
        assert!(matches!(trial.poll(&id), PairingPoll::Pending));
    }
}

#[test]
fn denied_confirmation_does_not_extend_the_review_session() {
    for client in CLIENTS {
        let (mut trial, id) = Trial::start(client);
        let session = trial.login(OWNER, None, Duration::ZERO);
        let review = trial.review(&session, &id);
        assert_eq!(
            trial.approve(&session, review, DECIDE, |_| Decision::Deny),
            Err(Refused)
        );
        assert_eq!(
            trial.accounts.session_account(&session, DECIDE),
            Ok(OWNER.id)
        );
        assert_eq!(
            trial.accounts.session_account(&session, REVIEW + IDLE),
            Err(Refused)
        );
        assert!(matches!(trial.poll(&id), PairingPoll::Pending));
    }
}

#[test]
fn session_expiry_at_submission_keeps_the_device_waiting() {
    for client in CLIENTS {
        let (mut trial, id) = Trial::start(client);
        let session = trial.login(OWNER, None, Duration::ZERO);
        let review = trial.review(&session, &id);
        let deadline = REVIEW + IDLE;
        assert_eq!(
            trial.accounts.session_account(
                &session,
                deadline
                    .checked_sub(Duration::from_nanos(1))
                    .expect("positive deadline")
            ),
            Ok(OWNER.id)
        );
        assert_eq!(
            trial.approve(&session, review, deadline, |_| panic!("unexpected lookup")),
            Err(Refused)
        );
        assert!(matches!(trial.poll(&id), PairingPoll::Pending));
    }
}

#[test]
fn replacing_a_session_cannot_reopen_the_account_budget() {
    for client in CLIENTS {
        let (mut trial, id) = Trial::start(client);
        let mut session = trial.login(OWNER, None, Duration::ZERO);
        for _ in 0..5 {
            let mut resolved = false;
            let result = trial.accounts.confirm_action(&session, REVIEW, |account| {
                trial
                    .pool
                    .review_bound(
                        REVIEW,
                        inventory::AccountId(account.0),
                        || {
                            resolved = true;
                            None
                        },
                        |_, _| panic!("unmatched code"),
                    )
                    .ok_or(Refused)
            });
            assert!(result.is_err());
            assert!(resolved);
            session = trial.login(OWNER, Some(&session), REVIEW);
        }
        let result = trial.accounts.confirm_action(&session, DECIDE, |account| {
            trial
                .pool
                .review_bound(
                    DECIDE,
                    inventory::AccountId(account.0),
                    || Some(&id),
                    |_, _| panic!("blocked account reached permissions"),
                )
                .ok_or(Refused)
        });
        assert!(result.is_err());
        assert!(matches!(trial.poll(&id), PairingPoll::Pending));
    }
}
