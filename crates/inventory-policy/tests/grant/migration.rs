// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T07 isolation of unbound issues after fresh pairing.

use spwk_depot_inventory_policy::api::{
    AccessLifetime, DeviceClient, DeviceGrant, GrantIssue, ProofHistory, RevocationReply, Rotation,
};

use super::{ACCESS, CLIENTS, LINK, SECOND, denied, rotate, sender, visible, withdraw};

fn reject(grant: &mut DeviceGrant, client: DeviceClient, foreign: GrantIssue) {
    denied(grant, foreign, ACCESS, SECOND);
    assert_eq!(
        grant.renew(client, foreign, ACCESS, SECOND, AccessLifetime::MAX),
        Rotation::Denied
    );
}

#[test]
fn an_unbound_issue_cannot_act_on_a_fresh_pairing() {
    for client in CLIENTS {
        // Keep every synthetic identifier except the signer identical across profiles.
        let (mut legacy, old) =
            DeviceGrant::issue(client, LINK, ACCESS.generation, AccessLifetime::MAX);
        let (mut paired, current) =
            DeviceGrant::issue_bound(sender(client), LINK, ACCESS.generation, AccessLifetime::MAX);
        let mut history = ProofHistory::new(3);

        reject(&mut paired, client, old);
        assert_eq!(
            withdraw(&mut paired, &mut history, client, old, 1),
            Ok(RevocationReply::Empty)
        );
        visible(&mut paired, current, SECOND);

        let next = rotate(&mut paired, current, client, SECOND);
        let other = rotate(&mut legacy, old, client, SECOND);
        for issue in [old, other] {
            reject(&mut paired, client, issue);
        }
        assert_eq!(
            withdraw(&mut paired, &mut history, client, other, 2),
            Ok(RevocationReply::Empty)
        );
        visible(&mut paired, next, SECOND);
        assert_eq!(
            withdraw(&mut paired, &mut history, client, next, 3),
            Ok(RevocationReply::Empty)
        );
        denied(&mut paired, next, ACCESS, SECOND);
    }
}
