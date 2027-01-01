// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! T07 admission under repeated starts from one of ten synthetic participants.

#![cfg(test)]

use core::time::Duration;

use spwk_depot_inventory_policy::api::{
    Admission, DeviceClient, Generation, InstallationId, InstanceId, InventoryId, PairingPool,
};

const PARTICIPANTS: u32 = 10;
const WAVES: u32 = 5;
const MINUTE: Duration = Duration::from_mins(1);
const MAX_STARTS: u32 = 20;
const REPEATED: u32 = 10;
const CLIENTS: [DeviceClient; 2] = [DeviceClient::Desktop, DeviceClient::Headless];

#[derive(Debug, Default, PartialEq, Eq)]
struct Starts {
    repeated: u32,
    others: u32,
}

fn simulate(busy: u32) -> Starts {
    let mut pool = PairingPool::new(InstanceId(1));
    let mut starts = Starts::default();
    let mut installation = 0;
    for wave in 0..WAVES {
        let now = MINUTE * wave;
        for participant in 0..PARTICIPANTS {
            let rounds = if participant == busy { REPEATED } else { 1 };
            for _ in 0..rounds {
                for client in CLIENTS {
                    installation += 1;
                    let decision = pool.start(
                        now,
                        client,
                        InventoryId(1),
                        InstallationId(installation),
                        Generation(1),
                    );
                    match decision {
                        Admission::Started(_) if participant == busy => starts.repeated += 1,
                        Admission::Started(_) => starts.others += 1,
                        Admission::RateLimited(_) | Admission::Full(_) => {}
                        Admission::Refused => panic!("monotonic starts must be valid"),
                        _ => panic!("unexpected admission {decision:?}"),
                    }
                }
            }
        }
    }
    starts
}

#[test]
fn the_instance_budget_alone_depends_on_arrival_order() {
    for busy in 0..PARTICIPANTS {
        let preceding = u32::try_from(CLIENTS.len()).expect("client count") * busy * WAVES;
        assert_eq!(
            simulate(busy),
            Starts {
                repeated: MAX_STARTS * WAVES - preceding,
                others: preceding
            },
            "busy participant at position {busy}"
        );
    }
}

#[test]
fn an_hour_of_continuous_requests_respects_both_windows_at_every_tick() {
    const INTERVAL: Duration = Duration::from_millis(100);
    const LIFETIME: Duration = Duration::from_mins(10);
    const CAPACITY: usize = 100;
    let mut pool = PairingPool::new(InstanceId(1));
    let mut admitted = Vec::<Duration>::new();
    let mut starts = 0;
    let mut limited = 0;
    let mut full = 0;
    let window = usize::try_from(MAX_STARTS).expect("window");
    let mut now = Duration::ZERO;
    while now < Duration::from_hours(1) {
        let recent = |start: &&Duration| now.saturating_sub(**start) < MINUTE;
        admitted.retain(|start| now.saturating_sub(*start) < LIFETIME);
        let decision = pool.start(
            now,
            DeviceClient::Desktop,
            InventoryId(1),
            InstallationId(1),
            Generation(1),
        );
        let check_wait = |oldest: &Duration, duration: Duration, seconds: u64| {
            let remaining = (*oldest + duration)
                .checked_sub(now)
                .expect("live entry")
                .as_millis();
            let expected = remaining.div_ceil(Duration::from_secs(1).as_millis());
            assert_eq!(u128::from(seconds), expected, "{now:?}");
        };
        if admitted.iter().filter(recent).count() >= window {
            let Admission::RateLimited(wait) = decision else {
                panic!("expected rate limit at {now:?}");
            };
            check_wait(
                admitted.iter().find(recent).expect("full minute"),
                MINUTE,
                wait.get(),
            );
            limited += 1;
        } else if admitted.len() >= CAPACITY {
            let Admission::Full(wait) = decision else {
                panic!("expected capacity limit at {now:?}");
            };
            check_wait(admitted.first().expect("full pool"), LIFETIME, wait.get());
            full += 1;
        } else {
            assert!(matches!(decision, Admission::Started(_)), "{now:?}");
            admitted.push(now);
            starts += 1;
        }
        now += INTERVAL;
    }
    assert_eq!((starts, limited, full), (600, 17_400, 18_000));
}
