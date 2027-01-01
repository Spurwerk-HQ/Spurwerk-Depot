// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Account identities and session observations shared by both PostgreSQL clients.

#[derive(Clone, Copy, Debug)]
pub(crate) enum Login {
    Migration,
    Runtime,
}

impl Login {
    pub(crate) const fn role(self) -> &'static str {
        match self {
            Self::Migration => "depot_owner",
            Self::Runtime => "depot_runtime",
        }
    }

    pub(crate) fn expected_session(self, database: &str) -> String {
        let role = self.role();
        let create = match self {
            Login::Migration => "t",
            Login::Runtime => "f",
        };
        format!(
            "{database}|{role}|{role}|cert:CN={role}|off|127.0.0.1|127.0.0.1|t|TLSv1.3|\
             /CN={role}|/CN=client-ca|t|t|{create}"
        )
    }
}
