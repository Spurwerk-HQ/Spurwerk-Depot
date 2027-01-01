// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! One independent handshake per synthetic policy case.

#[cfg(test)]
mod comparison;

use std::io::{self, Write};
use std::time::{Duration, SystemTime};

use crate::fixture::{Fixture, Identity};
use crate::observation::{self, Group, NAME, Observation};
use crate::{Trial, process};

#[derive(Clone, Copy)]
enum Profile {
    Strict,
    Compatible,
    ClassicalOnly,
}

impl Profile {
    const fn groups(self) -> &'static str {
        match self {
            Self::Strict => Group::Hybrid.name(),
            Self::Compatible => "X25519MLKEM768:P-384",
            Self::ClassicalOnly => Group::Classical.name(),
        }
    }
}

#[derive(Clone, Copy)]
enum Verification {
    Current,
    WrongHost,
    AfterExpiry,
}

#[derive(Clone, Copy)]
struct Case {
    server: Profile,
    client: Profile,
    identity: Identity,
    trusted: Identity,
    pin: Identity,
    verification: Verification,
}

const STRICT: Case = Case {
    server: Profile::Strict,
    client: Profile::Strict,
    identity: Identity::Initial,
    trusted: Identity::Initial,
    pin: Identity::Initial,
    verification: Verification::Current,
};

impl Case {
    fn check(self, fixture: &Fixture, name: &str, expected: Observation) -> Trial {
        let mut server = fixture.command();
        // The CLI reads the peer directly in this mode, without waiting for a console.
        server.args([
            "s_server",
            "-rev",
            "-4",
            "-accept",
            "127.0.0.1:0",
            "-naccept",
            "1",
            "-tls1_3",
            "-groups",
            self.server.groups(),
            "-cert",
            self.identity.certificate(),
            "-key",
            self.identity.key(),
            "-no_tx_cert_comp",
            "-no_rx_cert_comp",
            "-no_ticket",
            "-no_cache",
            "-num_tickets",
            "0",
            "-max_early_data",
            "0",
            "-recv_max_early_data",
            "0",
        ]);
        let mut client = fixture.command();
        client.args([
            "s_client",
            "-4",
            "-tls1_3",
            "-groups",
            self.client.groups(),
            "-servername",
            NAME,
            "-verify_return_error",
            "-showcerts",
            "-CAfile",
            self.trusted.certificate(),
            "-no-CApath",
            "-no-CAstore",
            "-no_tx_cert_comp",
            "-no_rx_cert_comp",
            "-no_ticket",
            "-no-interactive",
            "-nocommands",
        ]);
        let hostname = match self.verification {
            Verification::Current => NAME,
            Verification::WrongHost => "other.invalid",
            Verification::AfterExpiry => {
                let elapsed = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH)?;
                let after = elapsed + Duration::from_hours(48);
                client.arg("-attime").arg(after.as_secs().to_string());
                NAME
            }
        };
        client.args(["-verify_hostname", hostname]);
        let pin = crate::pin::Fingerprint::select(fixture, self.pin)?;
        let (connection, listener) = process::exchange(&mut server, |port| {
            process::complete(client.arg("-connect").arg(format!("127.0.0.1:{port}")))
        })?;
        let observed = observation::classify(
            connection.status.code(),
            &connection.output,
            &connection.errors,
            &listener.errors,
        );
        let observed = match observed {
            Some(Observation::Fresh(group)) => {
                Some(crate::pin::check(fixture, &connection.output, &pin, group)?)
            }
            other => other,
        };
        if !listener.status.success() || observed != Some(expected) {
            return Err(format!(
                "{name}: expected {expected:?}, saw {observed:?} (client {}, server {})",
                connection.status, listener.status
            )
            .into());
        }
        writeln!(io::stdout(), "{name}: {expected:?}")?;
        Ok(())
    }
}

fn cases() -> [(Case, &'static str, Observation); 12] {
    use Group::{Classical, Hybrid};
    use Identity::Rotated;
    use Observation::{ChangedPin, Expired, Fresh, NoCommonGroup, Untrusted, WrongName};
    use Profile::{ClassicalOnly, Compatible};

    let compatible = Case {
        server: Compatible,
        client: Compatible,
        ..STRICT
    };
    let replacement = Case {
        identity: Rotated,
        ..STRICT
    };
    let verified_replacement = Case {
        trusted: Rotated,
        ..replacement
    };
    [
        (STRICT, "Strict", Fresh(Hybrid)),
        (compatible, "Hybrid preference", Fresh(Hybrid)),
        (
            Case {
                client: ClassicalOnly,
                ..STRICT
            },
            "Strict server",
            NoCommonGroup,
        ),
        (
            Case {
                server: ClassicalOnly,
                ..STRICT
            },
            "Strict client",
            NoCommonGroup,
        ),
        (
            Case {
                client: ClassicalOnly,
                ..compatible
            },
            "Compatibility",
            Fresh(Classical),
        ),
        (
            Case {
                verification: Verification::WrongHost,
                ..STRICT
            },
            "Wrong host",
            WrongName,
        ),
        (
            Case {
                verification: Verification::AfterExpiry,
                ..STRICT
            },
            "Expired",
            Expired,
        ),
        (replacement, "Unknown replacement", Untrusted),
        (verified_replacement, "Previous pin", ChangedPin(Hybrid)),
        (
            Case {
                pin: Rotated,
                ..verified_replacement
            },
            "Rotation",
            Fresh(Hybrid),
        ),
        (
            Case {
                pin: Rotated,
                ..STRICT
            },
            "Retired pin",
            ChangedPin(Hybrid),
        ),
        (
            Case {
                trusted: Rotated,
                ..STRICT
            },
            "Retired identity",
            Untrusted,
        ),
    ]
}

pub(crate) fn run(fixture: &Fixture) -> Trial {
    for (case, name, expected) in cases() {
        case.check(fixture, name, expected)?;
    }
    Ok(())
}
