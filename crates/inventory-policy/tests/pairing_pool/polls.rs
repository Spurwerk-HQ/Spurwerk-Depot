// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Ordered T07 observations for both synthetic clients.

use core::time::Duration;
use std::io::{self, Write as _};

use spwk_depot_inventory_policy::api::{DeviceClient, PairingPoll, PairingPool};

use super::{LINK, MINUTE, WAVES};

const INTERVAL: Duration = Duration::from_secs(5);
const MINUTES_OPEN: u32 = 10;
const TICKS_PER_MINUTE: u32 = 12;

#[test]
fn ordered_decisions() -> io::Result<()> {
    let lifetime = MINUTE * MINUTES_OPEN;
    let mut pool = PairingPool::new(LINK.instance);
    let mut probes = Vec::new();
    let mut trace = String::new();
    let mut pending = 0;
    let mut expired = 0;
    for minute in 0..WAVES + MINUTES_OPEN {
        if minute < WAVES {
            probes.extend(super::burst(&mut pool, minute));
        }
        for tick in 0..TICKS_PER_MINUTE {
            let now = MINUTE * minute + INTERVAL * tick;
            for probe in &probes {
                let elapsed = now.checked_sub(probe.started).expect("issued attempt");
                if elapsed.is_zero() || elapsed > lifetime {
                    continue;
                }
                let client = match probe.client {
                    DeviceClient::Desktop => 'd',
                    DeviceClient::Headless => 'h',
                    other => panic!("unexpected client {other:?}"),
                };
                match pool.poll(now, &probe.id, probe.client, |_| panic!("no approval")) {
                    PairingPoll::Pending => {
                        assert!(elapsed < lifetime, "late poll at {now:?}");
                        pending += 1;
                        trace.push(client);
                    }
                    PairingPoll::Refused => {
                        assert_eq!(elapsed, lifetime, "premature expiry at {now:?}");
                        expired += 1;
                        trace.push(client.to_ascii_uppercase());
                    }
                    PairingPoll::SlowDown => panic!("timely poll delayed at {now:?}"),
                    PairingPoll::Issued { .. } => panic!("grant without approval at {now:?}"),
                    _ => panic!("unknown polling outcome at {now:?}"),
                }
            }
        }
    }
    assert_eq!(probes.len(), 100);
    assert_eq!(pending, 11_900);
    assert_eq!(expired, 100);
    writeln!(io::stdout().lock(), "polls-v3 {trace}")
}
