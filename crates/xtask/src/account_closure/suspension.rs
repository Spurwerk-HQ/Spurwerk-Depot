// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Suspension checks against a complete trusted membership snapshot.

use super::{
    ADMIN, AccountId, CLUB, ExistingMethod, HOME, IdentityPolicy, Inventory, NOW, ORIGINAL,
    Refused, Role, SUCCESSOR, inventory,
};

pub(super) fn suspend(
    policy: &mut IdentityPolicy,
    target: AccountId,
    administrators: &[AccountId],
    inventories: &[Inventory<'_>],
) -> Result<(), Refused> {
    policy.suspend(target, administrators, |current, account| {
        let decision =
            Inventory::check_successors(inventories, inventory::AccountId(account.0), |id| {
                super::is_active(current, id)
            });
        match decision {
            inventory::Decision::Allow => Ok(()),
            inventory::Decision::Deny => Err(Refused),
        }
    })
}

#[test]
fn suspension_keeps_memberships_but_requires_an_active_successor_at_each_step() {
    let mut policy = super::accounts();
    let session = super::login(&mut policy);
    let members = [
        super::member(ORIGINAL, Role::Owner),
        super::member(SUCCESSOR, Role::Owner),
    ];
    let inventories = [CLUB, HOME].map(|id| Inventory::new(id, &members));
    let admins = &[ADMIN.id];
    let method = ExistingMethod::Local(ORIGINAL.id);
    suspend(&mut policy, ORIGINAL.id, admins, &inventories).expect("two owners");
    assert_eq!(policy.existing_account(method), Err(Refused));
    assert_eq!(policy.session_account(&session, NOW), Err(Refused));
    assert_eq!(
        suspend(&mut policy, SUCCESSOR.id, admins, &inventories),
        Err(Refused)
    );
    policy.reactivate(ORIGINAL.id).expect("authorised");
    assert_eq!(policy.existing_account(method), Ok(ORIGINAL.id));
    suspend(&mut policy, SUCCESSOR.id, admins, &inventories).expect("original remains owner");
}

#[test]
fn inactive_or_unknown_accounts_stop_before_inventory_checks() {
    let mut policy = super::accounts();
    let admins = &[ADMIN.id];
    suspend(&mut policy, ORIGINAL.id, admins, &[]).expect("another administrator");
    for id in [ORIGINAL.id, super::REPLACEMENT.id] {
        assert_eq!(
            policy.suspend(id, admins, |_, _| panic!("unnecessary inventory check")),
            Err(Refused)
        );
    }
}
