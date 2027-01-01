// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Isolated PostgreSQL feasibility checks on a disposable Linux container.

mod claims;
mod cluster;
mod contention;
mod creation;
mod database_pair;
mod diagnostics;
mod driver;
mod engine;
mod grants;
mod instance;
mod isolation;
mod output;
mod profiles;
mod proofs;
mod removal;
mod renewals;
mod restart_data;
mod roles;
mod scenarios;
mod server_run;
mod session;
mod snapshot;
mod tls;
mod volume;

use std::env;
use std::error::Error;
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::Path;

use cluster::{Cluster, Profile};
use driver::{Driver, Harness};
use engine::Engine;

type Trial<T = ()> = Result<T, Box<dyn Error>>;

const INVENTORY_SEED: &str = concat!(
    include_str!("../sql/seed.sql"),
    include_str!("../sql/seed-original.sql"),
);

const USAGE: &str = "usage: spwk-depot-postgres-check docker|podman \
    [--inventory | --inventory-readback <test> | --tls [<test>] | --driver <test>]";

enum Check {
    Profiles,
    Inventory(Option<Driver>),
    Driver(Driver),
    Tls(Option<Driver>),
}

impl Check {
    fn parse(mut args: impl Iterator<Item = OsString>) -> Trial<Self> {
        match (args.next(), args.next(), args.next()) {
            (None, None, None) => Ok(Self::Profiles),
            (Some(mode), None, None) if mode == "--inventory" => Ok(Self::Inventory(None)),
            (Some(mode), Some(file), None) if mode == "--inventory-readback" => Harness::Inventory
                .driver(Path::new(&file))
                .map(|driver| Self::Inventory(Some(driver))),
            (Some(mode), file, None) if mode == "--tls" => file
                .as_deref()
                .map(|path| Harness::Tls.driver(Path::new(path)))
                .transpose()
                .map(Self::Tls),
            (Some(mode), Some(file), None) if mode == "--driver" => {
                Harness::Peer.driver(Path::new(&file)).map(Self::Driver)
            }
            _ => Err(USAGE.into()),
        }
    }

    fn mount(&self) -> Option<&Driver> {
        match self {
            Self::Profiles => None,
            Self::Driver(driver) => Some(driver),
            Self::Inventory(driver) | Self::Tls(driver) => driver.as_ref(),
        }
    }

    fn run(&self, engine: Engine) -> Trial {
        match self {
            Self::Profiles => self.in_cluster(engine, |cluster| {
                scenarios::run(cluster)?;
                Ok("Disposable PostgreSQL checks passed. \
                    Migration version and rollback checks passed on both profiles. \
                    Runtime isolation during migration passed on both profiles. \
                    Binary snapshots passed on both profiles. \
                    Restored stock, permissions, movements and events matched on all six restores. \
                    Both original links restored in both profiles. \
                    Restricted readers checked each archive without the live original. \
                    Runtime isolation during recovery passed on both profiles. \
                    Retired claims denied across re-pairing on three restores per profile. \
                    Fresh cluster recovery passed for both profiles without source databases. \
                    Missing grant recipient rolled back on both profiles. \
                    Server log markers checked on both profiles. \
                    Restricted login checks and rollback controls passed on both profiles. \
                    Temporary tables denied to both logins on both sources and recovery targets. \
                    Two distinct PostgreSQL restarts confirmed in the same cluster. \
                    All four databases retained their Depot rows across both restarts. \
                    Runtime access checked on all four databases before and after each restart. \
                    Database identities survived both restarts and only \
                    recovery targets changed on restore. \
                    Proof contention and restart passed on both profiles. \
                    Slot reclamation and second restart passed on both profiles. \
                    Renewal contention and persistent revocation passed on both profiles. \
                    Lot creation rollback and replay passed on both profiles.")
            }),
            Self::Inventory(reader) => run_inventory_profiles(|profile| {
                self.in_cluster(engine, |cluster| {
                    profiles::inventory::run(cluster, profile)?;
                    if reader.is_some() {
                        driver::Case::InventoryReadback(profile).run(cluster)?;
                    }
                    Ok(match profile {
                        Profile::Bundled => "Bundled inventory checks passed.",
                        Profile::Provided => "Provided inventory checks passed.",
                    })
                })
            }),
            Self::Driver(_) => self.in_cluster(engine, |cluster| {
                driver::peer_transactions(cluster)?;
                Ok("Rust driver and independent psql balance passed. \
                    Commit disconnect and replay passed.")
            }),
            Self::Tls(driver) => self.in_cluster(engine, |cluster| {
                profiles::run(cluster)?;
                tls::run(cluster, driver.as_ref())?;
                match driver {
                    Some(_) => Ok(
                        "Rust TLS 1.3, X25519, ALPN and PostgreSQL certificate checks passed. \
                        TLS commit disconnect and replay passed.",
                    ),
                    None => Ok("PostgreSQL TLS 1.3 and X25519 passed for both profiles, \
                         logins and rotation."),
                }
            }),
        }
    }

    fn in_cluster(
        &self,
        engine: Engine,
        check: impl FnOnce(&mut Cluster) -> Trial<&'static str>,
    ) -> Trial {
        let mut cluster = Cluster::start(engine, self.mount())?;
        let result = cluster.initialise().and_then(|()| check(&mut cluster));
        let message = with_cleanup(result, cluster.stop())?;
        writeln!(
            io::stdout(),
            "{message} Database container removal confirmed."
        )?;
        Ok(())
    }
}

fn run_inventory_profiles(mut run: impl FnMut(Profile) -> Trial) -> Trial {
    for profile in [Profile::Bundled, Profile::Provided] {
        run(profile)?;
    }
    Ok(())
}

fn main() -> Trial {
    let mut args = env::args_os().skip(1);
    let engine = Engine::parse(args.by_ref().take(1))?;
    Check::parse(args)?.run(engine)
}

fn with_cleanup<T>(result: Trial<T>, cleanup: Trial) -> Trial<T> {
    match (result, cleanup) {
        (Ok(value), Ok(())) => Ok(value),
        (Err(first), Err(second)) => Err(format!("{first}. Cleanup failed: {second}").into()),
        (Err(error), Ok(())) | (Ok(_), Err(error)) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::{Check, Profile};

    #[test]
    fn inventory_checks_both_profiles_in_separate_trials() {
        let mut started = Vec::new();
        super::run_inventory_profiles(|profile| {
            started.push(profile);
            Ok(())
        })
        .expect("both trials");
        assert!(matches!(
            started.as_slice(),
            [Profile::Bundled, Profile::Provided]
        ));
    }

    #[test]
    fn inventory_stops_on_failed_checks_or_unconfirmed_removal() {
        for failing_step in 1..=2 {
            for (check, cleanup) in [
                (Err("check"), Ok(())),
                (Ok(()), Err("cleanup")),
                (Err("check"), Err("cleanup")),
            ] {
                let mut started = 0;
                let result = super::run_inventory_profiles(|_| {
                    started += 1;
                    if started == failing_step {
                        return super::with_cleanup(
                            check.map_err(Into::into),
                            cleanup.map_err(Into::into),
                        );
                    }
                    Ok(())
                });
                assert!(result.is_err());
                assert_eq!(started, failing_step);
            }
        }
    }

    #[test]
    fn inventory_migrations_have_a_separate_socket_only_mode() {
        let choice = Check::parse(["--inventory".into()].into_iter()).expect("inventory profile");
        assert!(choice.mount().is_none());
        for extra in ["--tls", "--driver", "file"] {
            assert!(Check::parse(["--inventory".into(), extra.into()].into_iter()).is_err());
        }
    }

    #[test]
    fn only_the_tls_mode_can_enable_container_loopback() {
        assert!(matches!(
            Check::parse(std::iter::empty()),
            Ok(Check::Profiles)
        ));
        assert!(matches!(
            Check::parse(["--tls".into()].into_iter()),
            Ok(Check::Tls(None))
        ));
        for flags in [
            "--tls --driver file",
            "--tls missing extra",
            "--tls --tls",
            "--tls 127.0.0.1",
            "--driver",
            "--driver missing",
            "--test file",
            "--driver missing extra",
            "--inventory-readback",
            "--inventory-readback missing extra",
            "--inventory-readback --tls",
        ] {
            assert!(Check::parse(flags.split_whitespace().map(Into::into)).is_err());
        }
    }
}
