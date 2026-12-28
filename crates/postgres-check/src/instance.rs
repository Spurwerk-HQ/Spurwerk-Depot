// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Separate data and peer configuration for the disposable source and recovery servers.

use crate::Trial;
use crate::cluster::{Cluster, ServerAction};

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Instance {
    Source,
    Recovery,
}

impl Instance {
    pub(super) const fn directory(self) -> &'static str {
        match self {
            Self::Source => "/var/lib/postgresql/depot",
            Self::Recovery => "/var/lib/postgresql/rebuild",
        }
    }

    pub(super) fn init_options(self) -> impl Iterator<Item = &'static str> {
        let options = [
            "-D",
            self.directory(),
            "--auth-local=peer",
            "--auth-host=reject",
        ];
        // Both clusters share the trial's 192 MiB memory filesystem.
        let segment = match self {
            Self::Source => None,
            Self::Recovery => Some("--wal-segsize=1"),
        };
        options.into_iter().chain(segment)
    }

    fn peer_logins(self) -> String {
        let directory = self.directory();
        let logins = include_str!("../sql/peer-logins.sql");
        format!(
            "\\set ident_path {directory}/pg_ident.conf\n\
             \\set hba_path {directory}/pg_hba.conf\n{logins}"
        )
    }

    pub(super) fn install_roles(self, cluster: &Cluster) -> Trial {
        cluster.expect("postgres", "SHOW data_directory;", self.directory())?;
        cluster.expect("postgres", &self.peer_logins(), "")?;
        cluster.control(ServerAction::Restart)?;
        cluster.expect("postgres", "SHOW listen_addresses;", "")?;
        cluster.expect("postgres", "SHOW data_directory;", self.directory())
    }

    pub(super) fn require_empty(self, cluster: &Cluster) -> Trial {
        cluster.expect("postgres", "SHOW data_directory;", self.directory())?;
        cluster.expect(
            "postgres",
            "SELECT count(*) FROM pg_catalog.pg_database
             WHERE datname NOT IN ('template0', 'template1', 'postgres');
             SELECT count(*) FROM pg_catalog.pg_roles
             WHERE rolname IN ('depot_owner', 'depot_runtime');",
            "0\n0",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::Instance;

    #[test]
    fn setup_and_peer_files_stay_in_their_own_cluster() {
        for (instance, directory) in [
            (Instance::Source, "/var/lib/postgresql/depot"),
            (Instance::Recovery, "/var/lib/postgresql/rebuild"),
        ] {
            let options: Vec<_> = instance.init_options().collect();
            assert_eq!(
                &options[..4],
                ["-D", directory, "--auth-local=peer", "--auth-host=reject"]
            );
            let script = instance.peer_logins();
            assert!(script.starts_with(&format!(
                "\\set ident_path {directory}/pg_ident.conf\n\
                 \\set hba_path {directory}/pg_hba.conf\n"
            )));
            let outputs = script.lines().filter(|line| line.starts_with("\\g "));
            assert!(outputs.eq(["\\g :ident_path", "\\g :hba_path"]));
        }
    }
}
