// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T07 isolation of unbound issues after fresh pairing.

use spwk_depot_inventory_policy::api::{
    AccessLifetime, DeviceGrant, GrantIssue, ProofRefusal, Rotation,
};

use super::{ACCESS, CLIENTS, LINK, Requests, SECOND, denied, rotate, sender};

fn reject(requests: &mut Requests, grant: &mut DeviceGrant, foreign: GrantIssue) {
    requests.denied(grant, foreign, ACCESS);
    assert_eq!(
        requests
            .renewal(grant)
            .renew(foreign, ACCESS, AccessLifetime::MAX),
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
        let mut requests = Requests::new(client);

        reject(&mut requests, &mut paired, old);
        requests.withdraw(&mut paired, client, old);
        requests.visible(&mut paired, current, ACCESS);

        let next = requests.rotate(&mut paired, current);
        let other = rotate(&mut legacy, old, client, SECOND);
        for issue in [old, other] {
            reject(&mut requests, &mut paired, issue);
        }
        requests.withdraw(&mut paired, client, other);
        requests.visible(&mut paired, next, ACCESS);
        requests.withdraw(&mut paired, client, next);
        requests.denied(&mut paired, next, ACCESS);
    }
}

#[test]
fn the_wrong_route_cannot_upgrade_a_grant_or_retire_its_replacement() {
    for client in CLIENTS {
        let mut requests = Requests::new(client);
        let (mut legacy, _) =
            DeviceGrant::issue(client, LINK, ACCESS.generation, AccessLifetime::MAX);
        assert_eq!(
            requests.request(&mut legacy, client).unwrap_err(),
            ProofRefusal::Unbound
        );
        let (mut paired, first) =
            DeviceGrant::issue_bound(sender(client), LINK, ACCESS.generation, AccessLifetime::MAX);
        let next = requests.rotate(&mut paired, first);
        assert_eq!(
            paired.renew(client, first, ACCESS, SECOND, AccessLifetime::MAX),
            Rotation::Denied
        );
        requests.visible(&mut paired, next, ACCESS);
    }
}

#[test]
fn direct_reads_cannot_bypass_the_pairing_key() {
    for client in CLIENTS {
        let (mut grant, issue) =
            DeviceGrant::issue_bound(sender(client), LINK, ACCESS.generation, AccessLifetime::MAX);
        denied(&mut grant, issue, ACCESS, SECOND);
    }
}

#[test]
fn direct_rotation_cannot_bypass_the_pairing_key() {
    for client in CLIENTS {
        let (mut grant, issue) =
            DeviceGrant::issue_bound(sender(client), LINK, ACCESS.generation, AccessLifetime::MAX);
        assert_eq!(
            grant.renew(client, issue, ACCESS, SECOND, AccessLifetime::MAX),
            Rotation::Denied
        );
    }
}
