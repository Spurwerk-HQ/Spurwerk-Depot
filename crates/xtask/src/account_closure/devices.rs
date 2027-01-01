// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T07 approval collection and grant use on either side of a final closure.

use core::time::Duration;

use spwk_depot_inventory_policy::api::{
    AccessLifetime, Admission, AttemptId, Authority, Binding, Decision, DeviceClient, DeviceGrant,
    Generation, GrantId, GrantIssue, InstallationId, InstanceId, Intent, Inventory, InventoryId,
    KeyStatus, NonceRole, PairingError, PairingPoll, PairingPool, ProofHistory, ProofId, RecordId,
    ReservationEpoch, Role, Rotation, Sender, SignerId, VerifiedProof,
};

use super::{
    ADMIN, CLUB, HOME, ORIGINAL, REPLACEMENT, SUCCESSOR, accounts, close_with_devices, member,
    principal,
};

const LOCAL: InstanceId = InstanceId(1);
const REMOTE: InstanceId = InstanceId(2);
const EPOCH: ReservationEpoch = ReservationEpoch(1);
const POLL: Duration = Duration::from_secs(6);
const CLIENTS: [DeviceClient; 2] = [DeviceClient::Desktop, DeviceClient::Headless];

#[derive(Clone, Copy)]
struct Device {
    sender: Sender,
    rights: Authority,
}

impl Device {
    fn new(client: DeviceClient, id: u32, inventory: InventoryId) -> Self {
        Self {
            sender: Sender {
                client,
                signer: SignerId(id),
            },
            rights: Authority {
                binding: Binding {
                    instance: LOCAL,
                    inventory,
                    account: principal(ORIGINAL),
                    installation: InstallationId(id),
                    grant: GrantId(id),
                },
                generation: Generation(1),
                member: Decision::Allow,
                installation: Decision::Allow,
            },
        }
    }

    fn proof(self, status: KeyStatus, role: NonceRole, id: ProofId) -> VerifiedProof {
        VerifiedProof {
            sender: self.sender,
            status,
            id,
            deadline: role.until(EPOCH, Duration::from_secs(60)),
        }
    }

    fn start(self, pool: &mut PairingPool, history: &mut ProofHistory) -> AttemptId {
        let binding = self.rights.binding;
        let result = pool.start_bound(
            Duration::ZERO,
            history,
            self.proof(KeyStatus::Unpaired, NonceRole::Authorisation, ProofId(1)),
            binding.inventory,
            binding.installation,
            self.rights.generation,
        );
        let Ok(Admission::Started(id)) = result else {
            panic!("expected an available slot");
        };
        id
    }

    fn approve(self, pool: &mut PairingPool, id: &AttemptId) {
        let approval = pool
            .review_bound(
                Duration::ZERO,
                self.rights.binding.account,
                || Some(id),
                |_, _| self.rights,
            )
            .expect("matching pending attempt");
        assert_eq!(
            approval.approve(pool, Duration::ZERO, self.rights),
            Decision::Allow
        );
    }

    fn poll(
        self,
        pool: &mut PairingPool,
        history: &mut ProofHistory,
        id: &AttemptId,
    ) -> PairingPoll {
        pool.poll_bound(
            POLL,
            id,
            history,
            self.proof(KeyStatus::Unpaired, NonceRole::Authorisation, ProofId(2)),
            |_| self.rights,
        )
        .expect("fresh collection proof")
    }

    fn issue(self) -> (DeviceGrant, GrantIssue) {
        DeviceGrant::issue_bound(
            self.sender,
            self.rights.binding,
            self.rights.generation,
            AccessLifetime::MAX,
        )
    }

    fn renew(
        self,
        grant: &mut DeviceGrant,
        issue: GrantIssue,
        history: &mut ProofHistory,
        id: ProofId,
    ) -> Rotation {
        let proof = self.proof(KeyStatus::Paired, NonceRole::Authorisation, id);
        grant
            .authenticate_renewal(history, Some(proof), POLL)
            .expect("fresh renewal proof")
            .renew(issue, self.rights, AccessLifetime::MAX)
    }
}

#[test]
fn only_confirmed_attempts_of_the_departing_account_end_before_collection() {
    for client in CLIENTS {
        let mut policy = accounts();
        let owners = [
            member(ORIGINAL, Role::Owner),
            member(SUCCESSOR, Role::Owner),
        ];
        let mut inventories = [Inventory::new(CLUB, &owners)];
        let mut pool = PairingPool::new(LOCAL);
        let mut history = ProofHistory::new(EPOCH, 6);
        let departing = Device::new(client, 1, CLUB);
        let mut other = Device::new(client, 2, CLUB);
        other.rights.binding.account = principal(SUCCESSOR);
        let waiting = Device::new(client, 3, CLUB);
        let first = departing.start(&mut pool, &mut history);
        let second = other.start(&mut pool, &mut history);
        let third = waiting.start(&mut pool, &mut history);
        departing.approve(&mut pool, &first);
        other.approve(&mut pool, &second);

        close_with_devices(
            &mut policy,
            ORIGINAL.id,
            &[ADMIN.id],
            &mut inventories,
            &mut pool,
            &mut [],
        )
        .expect("remaining owner");
        policy
            .register_account(REPLACEMENT)
            .expect("address released");
        assert!(matches!(
            departing.poll(&mut pool, &mut history, &first),
            PairingPoll::Refused
        ));
        assert!(matches!(
            other.poll(&mut pool, &mut history, &second),
            PairingPoll::Issued { .. }
        ));
        assert!(matches!(
            waiting.poll(&mut pool, &mut history, &third),
            PairingPoll::Pending
        ));
    }
}

#[test]
fn closure_withdraws_rotated_and_original_issues_on_all_local_inventories() {
    for client in CLIENTS {
        let mut policy = accounts();
        let mut pool = PairingPool::new(LOCAL);
        let mut history = ProofHistory::new(EPOCH, 12);
        let owners = [
            member(ORIGINAL, Role::Owner),
            member(SUCCESSOR, Role::Owner),
        ];
        let mut inventories = [Inventory::new(CLUB, &owners), Inventory::new(HOME, &owners)];
        let first = Device::new(client, 1, CLUB);
        let second = Device::new(client, 2, HOME);
        let mut other = Device::new(client, 3, CLUB);
        other.rights.binding.account = principal(SUCCESSOR);
        let mut remote = Device::new(client, 4, CLUB);
        remote.rights.binding.instance = REMOTE;
        let devices = [first, second, other, remote];
        let [
            (mut club, original),
            (home, second_issue),
            (peer, peer_issue),
            (foreign, remote_issue),
        ] = devices.map(Device::issue);
        let Rotation::Issued(current) = first.renew(&mut club, original, &mut history, ProofId(1))
        else {
            panic!("rotation before closure");
        };
        let mut grants = [club, home, peer, foreign];
        let cases = [
            (first, current, Decision::Deny),
            (second, second_issue, Decision::Deny),
            (other, peer_issue, Decision::Allow),
            (remote, remote_issue, Decision::Allow),
        ];
        close_with_devices(
            &mut policy,
            ORIGINAL.id,
            &[ADMIN.id],
            &mut inventories,
            &mut pool,
            &mut grants,
        )
        .expect("both inventories keep an owner");
        policy.register_account(REPLACEMENT).expect("fresh account");

        // Supply the earlier positive rights snapshot to isolate withdrawal from membership checks.
        let checks = cases.into_iter().zip(&mut grants);
        for ((device, issue, access), grant) in checks {
            let proof = device.proof(KeyStatus::Paired, NonceRole::Inventory, ProofId(2));
            let read = grant
                .authenticate_inventory(&mut history, Some(proof), POLL)
                .expect("fresh inventory proof")
                .inventory(issue, device.rights, Intent::Read(RecordId(1)), || {
                    assert_eq!(access, Decision::Allow, "unexpected record lookup");
                    Ok::<_, ()>(())
                });
            let rotation = device.renew(grant, issue, &mut history, ProofId(3));
            if access == Decision::Deny {
                assert_eq!(read, Err(PairingError::Denied));
                assert_eq!(rotation, Rotation::Revoked);
            } else {
                assert_eq!(read, Ok(()));
                assert!(matches!(rotation, Rotation::Issued(_)));
            }
        }
    }
}

#[test]
fn failed_closure_keeps_confirmations_and_issued_devices() {
    for client in CLIENTS {
        let mut policy = accounts();
        let mut pool = PairingPool::new(LOCAL);
        let mut history = ProofHistory::new(EPOCH, 3);
        let owners = [member(ORIGINAL, Role::Owner)];
        let mut inventories = [Inventory::new(CLUB, &owners)];
        let pending = Device::new(client, 1, CLUB);
        let active = Device::new(client, 2, CLUB);
        let id = pending.start(&mut pool, &mut history);
        pending.approve(&mut pool, &id);
        let (grant, issue) = active.issue();
        let mut grants = [grant];
        assert!(
            close_with_devices(
                &mut policy,
                ORIGINAL.id,
                &[ADMIN.id],
                &mut inventories,
                &mut pool,
                &mut grants
            )
            .is_err()
        );
        assert!(matches!(
            pending.poll(&mut pool, &mut history, &id),
            PairingPoll::Issued { .. }
        ));
        assert!(matches!(
            active.renew(&mut grants[0], issue, &mut history, ProofId(1)),
            Rotation::Issued(_)
        ));
    }
}
