// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Indexed reads over the two T11 metadata populations.

use std::io::{self, Write};
use std::time::{Duration, Instant};

use super::Trial;
use super::cluster::Cluster;
use super::session::Login;

const CONNECTIONS: usize = 10;
const PHOTOS_PER_STEP: usize = 4;
const HOLDINGS: usize = 10_000;
const BATCHES: usize = HOLDINGS / CONNECTIONS;
const _: () = assert!(HOLDINGS.is_multiple_of(CONNECTIONS));
const LOOKUP: &str = "PREPARE lookup(text) AS
    SELECT id, (SELECT count(*) FROM volume.movement WHERE holding = h.id),
               (SELECT count(*) FROM volume.photo WHERE holding = h.id)
    FROM volume.holding h WHERE reference = $1;
    SELECT current_user;";

pub(super) fn run(cluster: &Cluster) -> Trial {
    cluster.expect("inventory", include_str!("../sql/volume.sql"), "")?;
    cluster.expect("inventory", "SELECT count(*) FROM volume.holding;", "10000")?;
    cluster.expect(
        "inventory",
        "SELECT count(*) FROM volume.movement;",
        "100000",
    )?;
    for previous in [0, PHOTOS_PER_STEP] {
        let photos = previous + PHOTOS_PER_STEP;
        let populate = format!(
            "INSERT INTO volume.photo
             SELECT h.id, n, sha256(convert_to(h.reference || ':' || n, 'UTF8'))
             FROM volume.holding h CROSS JOIN generate_series({}, {photos}) AS n;
             ANALYSE volume.photo;",
            previous + 1
        );
        cluster.expect("inventory", &populate, "")?;
        let expected = HOLDINGS * photos;
        cluster.expect(
            "inventory",
            "SELECT count(*) FROM volume.photo;",
            &expected.to_string(),
        )?;
        measure(cluster, photos)?;
    }
    Ok(())
}

fn measure(cluster: &Cluster, photos: usize) -> Trial {
    let mut connections = Vec::with_capacity(CONNECTIONS);
    for _ in 0..CONNECTIONS {
        let mut connection = cluster.login("inventory", Login::Runtime)?;
        connection.write(LOOKUP)?;
        if connection.row()? != "depot_runtime" {
            return Err("load test requires restricted sessions".into());
        }
        connections.push(connection);
    }
    let mut samples = Vec::with_capacity(BATCHES);
    for batch in 0..BATCHES {
        let start = Instant::now();
        for (index, connection) in connections.iter_mut().enumerate() {
            let id = sample_id(batch, index);
            connection.write(&format!("EXECUTE lookup('test-{id}');"))?;
        }
        for (index, connection) in connections.iter_mut().enumerate() {
            let id = sample_id(batch, index);
            if connection.row()? != format!("{id}|10|{photos}") {
                return Err("unexpected indexed holding or related record count".into());
            }
        }
        samples.push(start.elapsed());
    }
    for connection in connections {
        if !connection.finish()?.is_empty() {
            return Err("unexpected trailing rows in the load test".into());
        }
    }
    let timing = summarise(&mut samples)?;
    writeln!(
        io::stdout(),
        "photos={} sessions={CONNECTIONS} batches={BATCHES} lookups={HOLDINGS} \
         upper_median_us={} p95_us={} max_us={}",
        HOLDINGS * photos,
        timing.upper_median.as_micros(),
        timing.p95.as_micros(),
        timing.slowest.as_micros()
    )?;
    Ok(())
}

#[derive(Debug)]
struct BatchTiming {
    upper_median: Duration,
    p95: Duration,
    slowest: Duration,
}

fn summarise(samples: &mut [Duration]) -> Trial<BatchTiming> {
    if samples.len() != BATCHES {
        return Err("incomplete metadata workload".into());
    }
    samples.sort_unstable();
    let observed = |index| {
        samples
            .get(index)
            .copied()
            .ok_or("missing batch observation")
    };
    // Nearest rank counts from one.
    let rank = (BATCHES * 95).div_ceil(100);
    Ok(BatchTiming {
        upper_median: observed(BATCHES / 2)?,
        p95: observed(rank - 1)?,
        slowest: observed(BATCHES - 1)?,
    })
}

fn sample_id(batch: usize, index: usize) -> usize {
    1 + index * BATCHES + batch
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::{BATCHES, CONNECTIONS, HOLDINGS, sample_id, summarise};

    #[test]
    fn ten_sessions_cover_every_holding_exactly_once() {
        assert_eq!(CONNECTIONS, 10);
        let mut ids = Vec::new();
        for batch in 0..BATCHES {
            for session in 0..CONNECTIONS {
                ids.push(sample_id(batch, session));
            }
        }
        assert_eq!(ids.len(), HOLDINGS, "one lookup per holding");
        ids.sort_unstable();
        assert!(
            ids.into_iter().eq(1..=HOLDINGS),
            "missing or repeated holding"
        );
    }

    #[test]
    fn report_uses_the_full_ordered_population() {
        let mut samples: Vec<_> = (1..=1_000).rev().map(Duration::from_micros).collect();
        let timing = summarise(&mut samples).expect("complete metadata workload");
        assert_eq!(timing.upper_median.as_micros(), 501);
        assert_eq!(timing.p95.as_micros(), 950);
        assert_eq!(timing.slowest.as_micros(), 1_000);
        samples.pop().expect("last batch");
        assert!(summarise(&mut samples).is_err());
    }
}
