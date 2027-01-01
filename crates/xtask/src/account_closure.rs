// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T07 account closure with synthetic, independently confirmed identities and memberships.

mod devices;
mod suspension;

use core::time::Duration;

use spwk_depot_identity_policy::api::{
    AccountId, AddressId, Claim, Decision, Evidence, ExistingMethod, Identity, IdentityPolicy,
    Issuer, LocalAccount, Refused, SessionId, SessionLimits, Subject,
};
use spwk_depot_inventory_policy::api::{
    self as inventory, Action, Activity, HistoryActor, Inventory, InventoryId, Member, Revision,
    Role,
};

const ORIGINAL: LocalAccount = LocalAccount {
    id: AccountId(11),
    address: AddressId(91),
};
const SUCCESSOR: LocalAccount = LocalAccount {
    id: AccountId(12),
    address: AddressId(92),
};
const ADMIN: LocalAccount = LocalAccount {
    id: AccountId(13),
    address: AddressId(93),
};
const REPLACEMENT: LocalAccount = LocalAccount {
    id: AccountId(14),
    address: ORIGINAL.address,
};
const CLUB: InventoryId = InventoryId(1);
const HOME: InventoryId = InventoryId(2);
const PROVIDER: Issuer = Issuer(7);
const NOW: Duration = Duration::from_secs(60);
const MOVEMENT: Activity = Activity::Movement(Revision(20));
const SERVICE: Activity = Activity::Maintenance(Revision(21));

fn accounts() -> IdentityPolicy {
    IdentityPolicy::new(&[PROVIDER], &[ORIGINAL, SUCCESSOR, ADMIN]).expect("distinct accounts")
}

fn principal(account: LocalAccount) -> inventory::AccountId {
    inventory::AccountId(account.id.0)
}

fn member(account: LocalAccount, role: Role) -> Member<'static> {
    Member {
        account: principal(account),
        role,
        articles: &[],
        assigned_slots: &[],
        stocktake_grants: &[],
        movement_grants: &[],
        exact_locations: &[],
        movement_histories: &[],
    }
}

fn is_active(policy: &IdentityPolicy, id: inventory::AccountId) -> bool {
    policy
        .existing_account(ExistingMethod::Local(AccountId(id.0)))
        .is_ok()
}

fn close(
    policy: &mut IdentityPolicy,
    target: AccountId,
    administrators: &[AccountId],
    inventories: &mut [Inventory<'_>],
) -> Result<(), Refused> {
    let mut pool = inventory::PairingPool::new(inventory::InstanceId(1));
    close_with_devices(
        policy,
        target,
        administrators,
        inventories,
        &mut pool,
        &mut [],
    )
}

fn close_with_devices(
    policy: &mut IdentityPolicy,
    target: AccountId,
    administrators: &[AccountId],
    inventories: &mut [Inventory<'_>],
    pool: &mut inventory::PairingPool,
    grants: &mut [inventory::DeviceGrant],
) -> Result<(), Refused> {
    policy.close_account(target, administrators, |current, account| {
        let outcome = inventory::close_access(
            inventory::AccountId(account.0),
            inventories,
            pool,
            grants,
            |id| is_active(current, id),
        );
        match outcome {
            inventory::Decision::Allow => Ok(()),
            inventory::Decision::Deny => Err(Refused),
        }
    })
}

fn evidence(subject: u32) -> Evidence {
    Evidence {
        intended: PROVIDER,
        identity: Identity {
            issuer: PROVIDER,
            subject: Subject(subject),
        },
        address: Claim::Verified(ORIGINAL.address),
    }
}

fn login(policy: &mut IdentityPolicy) -> SessionId {
    let limits = SessionLimits::new(Duration::from_mins(60), Duration::from_hours(12))
        .expect("approved limits");
    policy
        .start_session(ExistingMethod::Local(ORIGINAL.id), None, NOW, limits)
        .expect("active")
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Block {
    SoleOwner,
    SuspendedOwner,
    UnconfirmedOwner,
    AmbiguousOwner,
    LastAdministrator,
    SuspendedAdministrator,
    DuplicateInventory,
}

#[test]
fn refusal_leaves_both_inventories_and_the_account_intact() {
    for reason in [
        Block::SoleOwner,
        Block::SuspendedOwner,
        Block::UnconfirmedOwner,
        Block::AmbiguousOwner,
        Block::LastAdministrator,
        Block::SuspendedAdministrator,
        Block::DuplicateInventory,
    ] {
        check_refusal(reason, [0, 1]);
        check_refusal(reason, [1, 0]);
    }
}

fn check_refusal(reason: Block, order: [usize; 2]) {
    let mut policy = accounts();
    let session = login(&mut policy);
    let owners = [
        member(ORIGINAL, Role::Owner),
        member(SUCCESSOR, Role::Owner),
    ];
    let mut other = vec![member(ORIGINAL, Role::Owner)];
    match reason {
        Block::SoleOwner => other.push(member(ADMIN, Role::Editor)),
        Block::SuspendedOwner => {
            other.push(member(ADMIN, Role::Owner));
            suspension::suspend(&mut policy, ADMIN.id, &[ORIGINAL.id], &[])
                .expect("active administrator");
        }
        Block::UnconfirmedOwner => other.push(member(REPLACEMENT, Role::Owner)),
        Block::AmbiguousOwner => {
            other.push(member(ADMIN, Role::Owner));
            other.push(member(ADMIN, Role::Viewer));
        }
        Block::SuspendedAdministrator => {
            other.push(member(SUCCESSOR, Role::Owner));
            suspension::suspend(&mut policy, ADMIN.id, &[ORIGINAL.id], &[])
                .expect("active administrator");
        }
        Block::LastAdministrator | Block::DuplicateInventory => {
            other.push(member(ADMIN, Role::Owner));
        }
    }
    let admins: &[AccountId] = match reason {
        Block::LastAdministrator => &[ORIGINAL.id],
        Block::SuspendedAdministrator => &[ORIGINAL.id, ADMIN.id],
        Block::SoleOwner
        | Block::SuspendedOwner
        | Block::UnconfirmedOwner
        | Block::AmbiguousOwner
        | Block::DuplicateInventory => &[SUCCESSOR.id],
    };
    let second = if reason == Block::DuplicateInventory {
        CLUB
    } else {
        HOME
    };
    let entries = [(MOVEMENT, principal(ORIGINAL))];
    let ids = [CLUB, second];
    let members = [owners.as_slice(), other.as_slice()];
    let mut inventories =
        order.map(|index| Inventory::from_history(ids[index], members[index], entries));
    assert_eq!(
        suspension::suspend(&mut policy, ORIGINAL.id, admins, &inventories),
        Err(Refused),
        "{reason:?} with order {order:?}"
    );
    assert_eq!(policy.session_account(&session, NOW), Ok(ORIGINAL.id));
    assert_eq!(
        close(&mut policy, ORIGINAL.id, admins, &mut inventories),
        Err(Refused),
        "{reason:?} with order {order:?}"
    );
    assert_eq!(policy.session_account(&session, NOW), Ok(ORIGINAL.id));
    assert!(policy.register_account(REPLACEMENT).is_err());
    for (index, store) in order.into_iter().zip(&inventories) {
        let log = store
            .owner_history(ids[index], principal(ORIGINAL))
            .expect("unchanged access");
        assert_eq!(log[0].actor, HistoryActor::Account(principal(ORIGINAL)));
    }
}

#[test]
fn retirement_after_suspension_also_covers_prior_memberships() {
    let mut policy = accounts();
    let owner = principal(ADMIN);
    let members = [member(ADMIN, Role::Owner), member(SUCCESSOR, Role::Owner)];
    let mut inventories = [Inventory::from_history(
        CLUB,
        &members,
        [
            (MOVEMENT, principal(ORIGINAL)),
            (SERVICE, principal(SUCCESSOR)),
            (Activity::Movement(Revision(22)), principal(ORIGINAL)),
        ],
    )];
    suspension::suspend(&mut policy, ORIGINAL.id, &[ADMIN.id], &inventories)
        .expect("former member");
    assert!(policy.register_account(REPLACEMENT).is_err());
    close(&mut policy, ORIGINAL.id, &[ADMIN.id], &mut inventories).expect("former member");
    let first = inventories[0].owner_history(CLUB, owner).expect("owner")[0].actor;
    assert!(matches!(first, HistoryActor::Former(_)));
    close(
        &mut policy,
        SUCCESSOR.id,
        &[ADMIN.id, SUCCESSOR.id],
        &mut inventories,
    )
    .expect("second active owner and administrator");
    let log = inventories[0]
        .owner_history(CLUB, owner)
        .expect("retained history");
    assert_eq!(log.len(), 3);
    assert_eq!(log[0].actor, first);
    assert_eq!(log[2].actor, first);
    assert!(matches!(log[1].actor, HistoryActor::Former(_)));
    assert_ne!(log[1].actor, first);
    policy
        .register_account(REPLACEMENT)
        .expect("address released only after closure");
    assert!(
        inventories[0]
            .owner_history(CLUB, principal(REPLACEMENT))
            .is_none()
    );
}

#[test]
fn two_departures_cannot_leave_an_inventory_without_an_active_owner() {
    for [first, remaining] in [[ORIGINAL, SUCCESSOR], [SUCCESSOR, ORIGINAL]] {
        let mut policy = accounts();
        let owners = [
            member(ORIGINAL, Role::Owner),
            member(SUCCESSOR, Role::Owner),
        ];
        let entries = [
            (MOVEMENT, principal(first)),
            (SERVICE, principal(remaining)),
        ];
        let mut inventories = [
            Inventory::from_history(CLUB, &owners, entries),
            Inventory::from_history(HOME, &owners, entries),
        ];
        close(&mut policy, first.id, &[ADMIN.id], &mut inventories).expect("two active owners");
        assert_eq!(
            close(&mut policy, remaining.id, &[ADMIN.id], &mut inventories),
            Err(Refused)
        );
        let [club, home] = [CLUB, HOME].map(|id| {
            let store = if id == CLUB {
                &inventories[0]
            } else {
                &inventories[1]
            };
            assert!(store.owner_history(id, principal(ADMIN)).is_none());
            assert!(store.owner_history(id, principal(first)).is_none());
            let log = store
                .owner_history(id, principal(remaining))
                .expect("remaining owner");
            assert_eq!(log[1].actor, HistoryActor::Account(principal(remaining)));
            let HistoryActor::Former(label) = log[0].actor else {
                panic!("closed account")
            };
            label
        });
        assert_eq!(club.number(), home.number());
        assert_ne!(club, home);
    }
}

#[test]
fn address_reuse_has_no_effect_on_closed_history_links_or_grants() {
    let mut policy = accounts();
    let session = login(&mut policy);
    let Decision::Pending(proposal) = policy.decide(evidence(1)) else {
        panic!("proposal")
    };
    let local = ExistingMethod::Local(ORIGINAL.id);
    policy.confirm(proposal, local).expect("confirmed link");
    let Decision::Pending(stale) = policy.decide(evidence(2)) else {
        panic!("second proposal")
    };
    let members = [
        member(ORIGINAL, Role::Editor),
        member(SUCCESSOR, Role::Owner),
    ];
    let user = principal(ORIGINAL);
    let owner = principal(SUCCESSOR);
    let mut inventories = [
        Inventory::from_history(CLUB, &members, [(MOVEMENT, user), (SERVICE, user)]),
        Inventory::from_history(HOME, &members, [(SERVICE, owner), (MOVEMENT, user)]),
    ];
    assert_eq!(
        inventories[0].grant_definitions(CLUB, owner, user),
        inventory::Decision::Allow
    );
    close(&mut policy, ORIGINAL.id, &[ADMIN.id], &mut inventories).expect("independent owners");
    assert_eq!(policy.session_account(&session, NOW), Err(Refused));
    assert_eq!(policy.existing_account(local), Err(Refused));
    assert!(policy.register_account(ORIGINAL).is_err());
    policy
        .register_account(REPLACEMENT)
        .expect("new account with released address");
    assert_eq!(policy.decide(evidence(1)), Decision::Denied);
    let fresh = ExistingMethod::Local(REPLACEMENT.id);
    assert_eq!(policy.confirm(stale, fresh), Err(Refused));
    assert!(matches!(policy.decide(evidence(2)), Decision::Pending(_)));
    assert_eq!(
        close(&mut policy, ORIGINAL.id, &[ADMIN.id], &mut inventories),
        Err(Refused)
    );
    for (store, id) in inventories.iter_mut().zip([CLUB, HOME]) {
        for retired in [user, principal(REPLACEMENT)] {
            assert_eq!(
                store.check(id, retired, Action::DefineFields),
                inventory::Decision::Deny
            );
            assert!(store.owner_history(id, retired).is_none());
            assert_eq!(
                store.grant_definitions(id, owner, retired),
                inventory::Decision::Deny
            );
        }
    }
    let club = inventories[0]
        .owner_history(CLUB, owner)
        .expect("club owner");
    let home = inventories[1]
        .owner_history(HOME, owner)
        .expect("home owner");
    assert!(inventories[0].owner_history(HOME, owner).is_none());
    assert_eq!(club.len(), 2);
    assert_eq!(club[0].activity, MOVEMENT);
    assert_eq!(club[1].activity, SERVICE);
    assert_eq!(club[0].actor, club[1].actor);
    assert_eq!(home[0].actor, HistoryActor::Account(owner));
    let (HistoryActor::Former(first), HistoryActor::Former(second)) =
        (club[0].actor, home[1].actor)
    else {
        panic!("former members")
    };
    assert_ne!(first, second);
    assert_eq!(first.inventory(), CLUB);
    assert_eq!(second.inventory(), HOME);
    assert_ne!(first.number(), second.number());
}
