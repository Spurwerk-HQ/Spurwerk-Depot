// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Two-session stock claims in the isolated database.

use super::Trial;
use super::cluster::Cluster;
use super::session::Response;

const ATTEMPTS: u8 = 2;

#[derive(Clone, Copy)]
struct Operation(u32);

#[derive(Clone, Copy)]
struct Article(u32);

#[derive(Clone, Copy)]
struct Member(u32);

#[derive(Clone, Copy)]
struct Revision(u32);

#[derive(Clone, Copy)]
struct Slot(u32);

#[derive(Clone, Copy)]
struct Claim {
    member: Member,
    operation: Operation,
    article: Article,
    revision: Revision,
    slot: Option<Slot>,
    reserved: i32,
    installed: i32,
}

const TURNOUT: Claim = Claim {
    member: Member(1),
    operation: Operation(1),
    article: Article(1),
    revision: Revision(0),
    slot: Some(Slot(1)),
    reserved: 1,
    installed: 0,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Outcome {
    Applied,
    Denied,
    Replay,
    Conflict,
    Review,
    UniqueConflict,
    Exhausted,
}

impl Claim {
    fn run(
        self,
        cluster: &Cluster,
        mut after_snapshot: impl FnMut(u8) -> Trial,
    ) -> Trial<(Outcome, u8)> {
        let parameters = format!(
            "\\set inventory 1\n\\set member {}\n\\set operation {}\n\\set article {}\n\
             \\set revision {}\n\\set slot {}\n\\set reserved {}\n\\set installed {}",
            self.member.0,
            self.operation.0,
            self.article.0,
            self.revision.0,
            self.slot
                .map_or_else(|| "NULL".to_owned(), |id| id.0.to_string()),
            self.reserved,
            self.installed,
        );
        for attempt in 1..=ATTEMPTS {
            let mut session = cluster.session("inventory")?;
            session.write(
                "BEGIN ISOLATION LEVEL SERIALIZABLE; SET LOCAL ROLE depot_runtime;
                SELECT 'ready' FROM depot.lot LIMIT 1;",
            )?;
            if session.row()? != "ready" {
                return Err("missing transaction snapshot".into());
            }
            after_snapshot(attempt)?;
            session.write(&parameters)?;
            session.write(include_str!("../sql/move.sql"))?;
            let result = match session.response()? {
                Response::Serialisation => continue,
                Response::UniqueViolation => Outcome::UniqueConflict,
                Response::PermissionDenied => return Err("runtime lacks table privileges".into()),
                Response::Rows(rows) => match rows.as_str() {
                    "applied" => Outcome::Applied,
                    "denied" => Outcome::Denied,
                    "replay" => Outcome::Replay,
                    "conflict" => Outcome::Conflict,
                    "review" => Outcome::Review,
                    _ => return Err(format!("unexpected claim result: {rows}").into()),
                },
            };
            return Ok((result, attempt));
        }
        Ok((Outcome::Exhausted, ATTEMPTS))
    }

    fn expect(self, cluster: &Cluster, expected: Outcome) -> Trial {
        verify(self.run(cluster, |_| Ok(()))?, expected, 1)
    }
}

fn verify(observed: (Outcome, u8), expected: Outcome, attempts: u8) -> Trial {
    if observed != (expected, attempts) {
        return Err(format!("unexpected claim outcome and attempt count: {observed:?}").into());
    }
    Ok(())
}

pub(super) fn competing_claims(cluster: &Cluster) -> Trial {
    let other = Claim {
        member: Member(2),
        operation: Operation(2),
        slot: Some(Slot(2)),
        ..TURNOUT
    };
    let result = other.run(cluster, |attempt| {
        if attempt == 1 {
            TURNOUT.expect(cluster, Outcome::Applied)?;
        }
        Ok(())
    })?;
    verify(result, Outcome::Review, 2)?;
    TURNOUT.expect(cluster, Outcome::Replay)?;
    Claim {
        slot: Some(Slot(3)),
        ..TURNOUT
    }
    .expect(cluster, Outcome::Conflict)?;
    let spare = Claim {
        article: Article(3),
        operation: Operation(3),
        ..TURNOUT
    };
    spare.expect(cluster, Outcome::UniqueConflict)?;
    cluster.expect(
        "inventory",
        "SELECT reserved,revision FROM depot.lot
        WHERE inventory=1 AND article=3;",
        "0|0",
    )?;
    let request = Claim {
        member: Member(2),
        slot: Some(Slot(4)),
        ..spare
    };
    let invalidate = "UPDATE depot.lot SET revision=revision WHERE inventory=1 AND article=3;";
    let blocked = spare.run(cluster, |attempt| {
        if attempt == 1 {
            cluster.expect("inventory", invalidate, "")?;
        }
        Ok(())
    })?;
    verify(blocked, Outcome::UniqueConflict, 2)?;
    let exhausted = request.run(cluster, |_| cluster.expect("inventory", invalidate, ""))?;
    verify(exhausted, Outcome::Exhausted, ATTEMPTS)?;
    let revoked = request.run(cluster, |attempt| {
        if attempt == 1 {
            cluster.expect(
                "inventory",
                "DELETE FROM depot.permission WHERE inventory=1 AND member=2;",
                "",
            )?;
            cluster.expect("inventory", invalidate, "")?;
        }
        Ok(())
    })?;
    verify(revoked, Outcome::Denied, 2)?;
    cluster.expect(
        "inventory",
        "SELECT count(*) FROM depot.movement JOIN depot.event
        USING (inventory, operation);",
        "1",
    )
}

pub(super) fn split_lot(cluster: &Cluster) -> Trial {
    let reserve = Claim {
        article: Article(2),
        operation: Operation(4),
        reserved: 4,
        slot: None,
        ..TURNOUT
    };
    reserve.expect(cluster, Outcome::Applied)?;
    let install = Claim {
        operation: Operation(5),
        revision: Revision(1),
        reserved: -3,
        installed: 3,
        ..reserve
    };
    install.expect(cluster, Outcome::Applied)?;
    install.expect(cluster, Outcome::Replay)
}
