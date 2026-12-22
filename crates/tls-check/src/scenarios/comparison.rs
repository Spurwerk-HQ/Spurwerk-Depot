// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Export the exact handshake inputs and expectations for the offline T10 comparison.

use std::io::{self, Write};

use super::{Group, Identity, Observation, Profile, Verification, cases};

fn offer(profile: Profile) -> u8 {
    match profile {
        Profile::Strict => b'S',
        Profile::Compatible => b'B',
        Profile::ClassicalOnly => b'C',
    }
}

fn leaf(identity: Identity) -> u8 {
    match identity {
        Identity::Initial => b'A',
        Identity::Rotated => b'B',
    }
}

fn outcome(result: Observation) -> u8 {
    match result {
        Observation::Fresh(Group::Hybrid) => b'H',
        Observation::Fresh(Group::Classical) => b'C',
        Observation::NoCommonGroup => b'G',
        Observation::WrongName => b'N',
        Observation::Expired => b'E',
        Observation::Untrusted => b'U',
        Observation::ChangedPin(Group::Hybrid) => b'P',
        Observation::ChangedPin(Group::Classical) => panic!("unexpected classical pin case"),
    }
}

#[test]
fn transport_cases() -> io::Result<()> {
    let mut trace = Vec::new();
    for (case, _, expected) in cases() {
        let verification = match case.verification {
            Verification::Current => b'V',
            Verification::WrongHost => b'N',
            Verification::AfterExpiry => b'E',
        };
        trace.extend_from_slice(&[
            offer(case.server),
            offer(case.client),
            leaf(case.identity),
            leaf(case.trusted),
            leaf(case.pin),
            verification,
            outcome(expected),
        ]);
    }
    assert_eq!(
        trace,
        concat!(
            "SSAAAVH", "BBAAAVH", "SCAAAVG", "CSAAAVG", "BCAAAVC", "SSAAANN", "SSAAAEE", "SSBAAVU",
            "SSBBAVP", "SSBBBVH", "SSAABVP", "SSABAVU"
        )
        .as_bytes()
    );
    let mut output = io::stdout().lock();
    output.write_all(b"transport-v1 ")?;
    output.write_all(&trace)?;
    writeln!(output)
}
