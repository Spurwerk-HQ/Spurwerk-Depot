// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Fresh synthetic requests on one service clock for the grant traces.

use spwk_depot_inventory_policy::api::{
    AccessLifetime, Authority, DeviceClient, DeviceGrant, GrantIssue, GrantRequest, KeyStatus,
    NonceRole, PairingError, ProofHistory, ProofId, ProofRefusal, RenewalRequest, ReservationEpoch,
    RevocationReply, Rotation, VerifiedProof,
};

use super::{ACCESS, READ, SECOND, WAGON, sender};

const EPOCH: ReservationEpoch = ReservationEpoch(1);
pub(super) struct Requests {
    client: DeviceClient,
    history: ProofHistory,
    sequence: u32,
}

impl Requests {
    pub(super) fn new(client: DeviceClient) -> Self {
        Self {
            client,
            history: ProofHistory::new(EPOCH, 1_000),
            sequence: 0,
        }
    }

    fn next(&mut self, role: NonceRole, client: DeviceClient) -> VerifiedProof {
        self.sequence += 1;
        VerifiedProof {
            sender: sender(client),
            id: ProofId(self.sequence),
            status: KeyStatus::Paired,
            deadline: role.until(EPOCH, SECOND * 60),
        }
    }

    pub(super) fn admit<'a>(&'a mut self, grant: &'a mut DeviceGrant) -> GrantRequest<'a> {
        self.request(grant, self.client).expect("matched sender")
    }

    pub(super) fn request<'a>(
        &'a mut self,
        grant: &'a mut DeviceGrant,
        client: DeviceClient,
    ) -> Result<GrantRequest<'a>, ProofRefusal> {
        let evidence = self.next(NonceRole::Inventory, client);
        grant.authenticate_inventory(&mut self.history, Some(evidence), SECOND)
    }

    pub(super) fn renewal<'a>(&'a mut self, grant: &'a mut DeviceGrant) -> RenewalRequest<'a> {
        let evidence = self.next(NonceRole::Authorisation, self.client);
        grant
            .authenticate_renewal(&mut self.history, Some(evidence), SECOND)
            .expect("matched sender")
    }

    pub(super) fn rotate(&mut self, grant: &mut DeviceGrant, old: GrantIssue) -> GrantIssue {
        let Rotation::Issued(next) = self.renewal(grant).renew(old, ACCESS, AccessLifetime::MAX)
        else {
            panic!("rotation refused");
        };
        assert_ne!(next, old);
        next
    }

    pub(super) fn denied(
        &mut self,
        grant: &mut DeviceGrant,
        issue: GrantIssue,
        current: Authority,
    ) {
        assert_eq!(
            self.admit(grant)
                .inventory(issue, current, READ, || -> Result<(), ()> {
                    panic!("denied read reached storage");
                }),
            Err(PairingError::Denied)
        );
    }

    pub(super) fn visible(
        &mut self,
        grant: &mut DeviceGrant,
        issue: GrantIssue,
        current: Authority,
    ) {
        assert_eq!(
            self.admit(grant)
                .inventory(issue, current, READ, || Ok::<_, ()>(WAGON)),
            Ok(WAGON)
        );
    }

    pub(super) fn withdraw(
        &mut self,
        grant: &mut DeviceGrant,
        client: DeviceClient,
        issue: GrantIssue,
    ) {
        let evidence = self.next(NonceRole::Authorisation, client);
        assert_eq!(
            DeviceGrant::revoke_from_device(&mut self.history, Some(evidence), SECOND, || {
                Some((grant, issue))
            }),
            Ok(RevocationReply::Empty)
        );
    }
}
