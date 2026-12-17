// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Indexed reads over the two T11 metadata populations.

use std::io::{self, Write};
use std::time::Instant;

use super::Trial;
use super::cluster::Cluster;
use super::session::Login;

const CONNECTIONS: usize = 10;
const PHOTOS_PER_STEP: usize = 4;
const BATCHES: usize = 10;
const HOLDINGS: usize = 10_000;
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
    samples.sort_unstable();
    let median = samples
        .get(BATCHES / 2)
        .ok_or("missing batch observation")?;
    let slowest = samples.last().ok_or("missing last observation")?;
    writeln!(
        io::stdout(),
        "photos={} sessions={CONNECTIONS} batches={BATCHES} upper_median_us={} max_us={}",
        HOLDINGS * photos,
        median.as_micros(),
        slowest.as_micros()
    )?;
    Ok(())
}

fn sample_id(batch: usize, index: usize) -> usize {
    let step = HOLDINGS / (CONNECTIONS * BATCHES);
    1 + (batch * CONNECTIONS + index) * step
}
