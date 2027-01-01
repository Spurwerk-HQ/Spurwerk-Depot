// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Account and attempt continuity from code matching to a device decision.

use core::time::Duration;

use spwk_depot_inventory_policy::api::{
    AccountId, Admission, AttemptId, Authority, Binding, Decision, DeviceClient, Generation,
    InstallationId, InventoryId, PairingPoll, PairingReview,
};

use super::{ACCESS, CLIENTS, LINK, MINUTE, POLL, Service, common, evidence};

const NOW: Duration = Duration::ZERO;
const OTHER: AccountId = AccountId(42);

fn rights(inventory: InventoryId, installation: InstallationId) -> Authority {
    assert_eq!(inventory, LINK.inventory);
    assert_eq!(installation, LINK.installation);
    ACCESS
}

impl Service {
    fn review<'a>(&mut self, now: Duration, id: &'a AttemptId) -> PairingReview<'a> {
        self.pool
            .review_bound(now, LINK.account, || Some(id), rights)
            .expect("matched device")
    }

    pub(super) fn confirm(&mut self, now: Duration, id: &AttemptId) -> Decision {
        self.review(now, id).approve(&mut self.pool, now, ACCESS)
    }

    fn collect(&mut self, client: DeviceClient, id: &AttemptId, number: u32) -> PairingPoll {
        self.pool
            .poll_bound(
                POLL,
                id,
                &mut self.history,
                evidence(client, number, POLL),
                |_| ACCESS,
            )
            .expect("fresh evidence")
    }
}

#[test]
fn an_attempt_handle_alone_cannot_decide_a_bound_request() {
    for client in CLIENTS {
        let mut service = Service::new(1);
        let id = service.begin(Duration::ZERO, evidence(client, 1, Duration::ZERO));
        assert_eq!(
            service.pool.approve(Duration::ZERO, &id, ACCESS),
            Decision::Deny
        );
        assert_eq!(service.pool.deny(Duration::ZERO, &id), Decision::Deny);
    }
}

#[test]
fn the_review_is_bound_to_the_matched_attempt_and_its_original_deadline() {
    for client in CLIENTS {
        let mut service = Service::new(4);
        let first = service.begin(NOW, evidence(client, 1, NOW));
        let second = service.begin(NOW, evidence(client, 2, NOW));
        let review = service.review(POLL, &second);
        assert_eq!(review.client(), client);
        assert_eq!(review.inventory(), LINK.inventory);
        assert_eq!(review.installation(), LINK.installation);
        assert_eq!(
            review.remaining(),
            (MINUTE * 10).checked_sub(POLL).expect("before expiry")
        );
        assert_eq!(
            review.approve(&mut service.pool, POLL, ACCESS),
            Decision::Allow
        );
        assert!(matches!(
            service.collect(client, &first, 3),
            PairingPoll::Pending
        ));
        assert!(matches!(
            service.collect(client, &second, 4),
            PairingPoll::Issued { .. }
        ));
    }
}

fn fail_matches(service: &mut Service, count: usize) {
    for _ in 0..count {
        let mut called = false;
        let result = service.pool.review_bound(
            NOW,
            LINK.account,
            || {
                called = true;
                None
            },
            |_, _| panic!("unmatched code"),
        );
        assert!(called);
        assert!(result.is_none());
    }
}

#[test]
fn failed_matches_block_before_lookup_across_both_builds() {
    let mut service = Service::new(2);
    let first = service.begin(NOW, evidence(DeviceClient::Desktop, 1, NOW));
    let second = service.begin(NOW, evidence(DeviceClient::Headless, 2, NOW));
    fail_matches(&mut service, 5);
    let mut calls = 0;
    for id in [&first, &second] {
        let result = service.pool.review_bound(
            NOW,
            LINK.account,
            || {
                calls += 1;
                Some(id)
            },
            rights,
        );
        assert!(result.is_none());
    }
    assert_eq!(calls, 0);
    assert!(
        service
            .pool
            .review_bound(NOW, OTHER, || Some(&first), rights)
            .is_none()
    );
    assert!(
        service
            .pool
            .review_bound(NOW, LINK.account, || panic!("borrowed budget"), rights)
            .is_none()
    );
}

#[test]
fn matches_neither_spend_nor_clear_a_failure_across_restores() {
    for client in CLIENTS {
        let mut service = Service::new(2);
        let id = service.begin(NOW, evidence(client, 1, NOW));
        for _ in 0..5 {
            service.review(NOW, &id);
            fail_matches(&mut service, 1);
        }
        service.pool.invalidate_on_restore();
        let replacement = service.begin(NOW, evidence(client, 2, NOW));
        let result = service
            .pool
            .review_bound(NOW, LINK.account, || Some(&replacement), rights);
        assert!(result.is_none());
    }
}

#[test]
fn a_changed_principal_permission_or_generation_cannot_confirm() {
    for client in CLIENTS {
        let mut service = Service::new(2);
        let id = service.begin(NOW, evidence(client, 1, NOW));
        for current in [
            Authority {
                binding: common::other_grant(),
                ..ACCESS
            },
            Authority {
                binding: Binding {
                    account: OTHER,
                    ..LINK
                },
                ..ACCESS
            },
            Authority {
                generation: Generation(99),
                ..ACCESS
            },
            Authority {
                member: Decision::Deny,
                ..ACCESS
            },
            Authority {
                installation: Decision::Deny,
                ..ACCESS
            },
        ] {
            let review = service.review(NOW, &id);
            assert_eq!(
                review.approve(&mut service.pool, NOW, current),
                Decision::Deny
            );
        }
        fail_matches(&mut service, 4);
        let result = service.pool.review_bound(
            NOW,
            LINK.account,
            || Some(&id),
            |_, _| Authority {
                member: Decision::Deny,
                ..ACCESS
            },
        );
        assert!(result.is_none());
        assert_eq!(service.confirm(NOW, &id), Decision::Allow);
        assert!(matches!(
            service.collect(client, &id, 2),
            PairingPoll::Issued { .. }
        ));
    }
}

#[test]
fn the_first_decision_closes_other_reviews() {
    for client in CLIENTS {
        let mut service = Service::new(4);
        let id = service.begin(NOW, evidence(client, 1, NOW));
        let other = service.review(NOW, &id);
        assert_eq!(service.confirm(NOW, &id), Decision::Allow);
        assert_eq!(
            other.decline(&mut service.pool, NOW, LINK.account),
            Decision::Deny
        );
        assert!(matches!(
            service.collect(client, &id, 2),
            PairingPoll::Issued { .. }
        ));

        let id = service.begin(POLL, evidence(client, 3, POLL));
        let other = service.review(POLL, &id);
        let foreign = service.review(POLL, &id);
        assert_eq!(
            foreign.decline(&mut service.pool, POLL, OTHER),
            Decision::Deny
        );
        let review = service.review(POLL, &id);
        assert_eq!(
            review.decline(&mut service.pool, POLL, LINK.account),
            Decision::Allow
        );
        assert_eq!(
            other.approve(&mut service.pool, POLL, ACCESS),
            Decision::Deny
        );
        assert!(matches!(
            service.collect(client, &id, 4),
            PairingPoll::Refused
        ));
    }
}

#[test]
fn only_a_live_bound_attempt_reaches_the_permission_lookup() {
    for client in CLIENTS {
        let mut service = Service::new(2);
        let retired = service.begin(NOW, evidence(client, 1, NOW));
        service.pool.invalidate_on_restore();
        let live = service.begin(NOW, evidence(client, 2, NOW));
        let Admission::Started(unbound) = service.pool.start(
            NOW,
            client,
            LINK.inventory,
            LINK.installation,
            ACCESS.generation,
        ) else {
            panic!("expected unbound fixture");
        };
        for id in [&retired, &unbound] {
            let result = service.pool.review_bound(
                NOW,
                LINK.account,
                || Some(id),
                |_, _| panic!("unmatched request"),
            );
            assert!(result.is_none());
        }
        let review = service.review(NOW, &live);
        assert_eq!(
            format!("{review:?}"),
            format!("PairingReview {{ client: {client:?}, .. }}")
        );
        assert_eq!(
            review.approve(&mut service.pool, NOW, ACCESS),
            Decision::Allow
        );
        let result = service.pool.review_bound(
            NOW,
            LINK.account,
            || Some(&live),
            |_, _| panic!("already confirmed"),
        );
        assert!(result.is_none());
    }
}

#[test]
fn a_retired_match_cannot_advance_the_replacement_pool() {
    for client in CLIENTS {
        let mut service = Service::new(2);
        let retired = service.begin(NOW, evidence(client, 1, NOW));
        service.pool.invalidate_on_restore();
        let replacement = service.begin(NOW, evidence(client, 2, NOW));
        let stale = service.pool.review_bound(
            MINUTE * 10,
            OTHER,
            || Some(&retired),
            |_, _| panic!("retired attempt"),
        );
        assert!(stale.is_none());
        assert_eq!(service.confirm(NOW, &replacement), Decision::Allow);
    }
}

#[test]
fn a_retired_match_cannot_prune_another_accounts_failures() {
    for client in CLIENTS {
        let mut service = Service::new(1);
        let retired = service.begin(NOW, evidence(client, 1, NOW));
        service.pool.invalidate_on_restore();
        fail_matches(&mut service, 5);
        let stale = service.pool.review_bound(
            MINUTE * 10,
            OTHER,
            || Some(&retired),
            |_, _| panic!("retired attempt"),
        );
        assert!(stale.is_none());
        let blocked = service.pool.review_bound(
            NOW,
            LINK.account,
            || panic!("account budget reset by a retired handle"),
            rights,
        );
        assert!(blocked.is_none());
    }
}

#[test]
fn restore_and_expiry_invalidate_an_open_review() {
    for client in CLIENTS {
        let mut service = Service::new(2);
        let first = service.begin(NOW, evidence(client, 1, NOW));
        let before = service.review(NOW, &first);
        service.pool.invalidate_on_restore();
        let second = service.begin(NOW, evidence(client, 2, NOW));
        assert_eq!(
            before.approve(&mut service.pool, NOW, ACCESS),
            Decision::Deny
        );
        let review = service.review(MINUTE * 9, &second);
        assert_eq!(review.remaining(), MINUTE);
        assert_eq!(
            review.approve(&mut service.pool, MINUTE * 10, ACCESS),
            Decision::Deny
        );
    }
}
