// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Two-session stock claims in the isolated database.

use super::Trial;
use super::cluster::{Cluster, Profile};
use super::session::{Login, Response, Session};

const ATTEMPTS: u8 = 2;
const LIVE: &str = "inventory";
const BEGIN: &str = "BEGIN ISOLATION LEVEL SERIALIZABLE;";

#[derive(Clone, Copy)]
struct Generation(u32);

#[derive(Clone, Copy)]
struct Pairing(u32);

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
    generation: Generation,
    pairing: Pairing,
    operation: Operation,
    article: Article,
    revision: Revision,
    slot: Option<Slot>,
    reserved: i32,
    installed: i32,
}

const TURNOUT: Claim = Claim {
    member: Member(1),
    generation: Generation(1),
    pairing: Pairing(1),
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
    fn submit(self, session: &mut Session) -> Trial {
        session.write("PREPARE movement AS")?;
        session.write(include_str!("../sql/move.sql"))?;
        session.write(&format!(
            "EXECUTE movement(1, {}, {}, {}, {}, {}, {}, {}, {}, {});",
            self.member.0,
            self.generation.0,
            self.pairing.0,
            self.operation.0,
            self.article.0,
            self.revision.0,
            self.slot
                .map_or_else(|| "NULL".to_owned(), |id| id.0.to_string()),
            self.reserved,
            self.installed,
        ))?;
        session.write("COMMIT;")
    }

    fn without_reply(self, cluster: &Cluster) -> Trial {
        let mut session = cluster.login(LIVE, Login::Runtime)?;
        session.write(BEGIN)?;
        session.write(r"\o /dev/null")?;
        self.submit(&mut session)?;
        if !session.finish()?.is_empty() {
            return Err("unexpected reply to the unacknowledged movement".into());
        }
        Ok(())
    }

    fn check_receipt(self, row: &str) -> Trial<Outcome> {
        let (status, revision) = row.split_once('|').ok_or("missing receipt column")?;
        let expected = self.revision.0.checked_add(1).ok_or("revision overflow")?;
        match (status, revision) {
            ("applied", value) if value.parse::<u32>()? == expected => Ok(Outcome::Applied),
            ("replay", value) if value.parse::<u32>()? == expected => Ok(Outcome::Replay),
            ("denied", "") => Ok(Outcome::Denied),
            ("conflict", "") => Ok(Outcome::Conflict),
            ("review", "") => Ok(Outcome::Review),
            _ => Err("unexpected claim result or receipt revision".into()),
        }
    }

    fn run(
        self,
        cluster: &Cluster,
        database: &str,
        mut after_snapshot: impl FnMut(u8) -> Trial,
    ) -> Trial<(Outcome, u8)> {
        for attempt in 1..=ATTEMPTS {
            let mut session = cluster.login(database, Login::Runtime)?;
            session.write(BEGIN)?;
            session.write("SELECT 'ready' FROM depot.lot LIMIT 1;")?;
            if session.row()? != "ready" {
                return Err("missing transaction snapshot".into());
            }
            after_snapshot(attempt)?;
            self.submit(&mut session)?;
            let result = match session.response()? {
                Response::Serialisation => continue,
                Response::UniqueViolation => Outcome::UniqueConflict,
                Response::PermissionDenied => return Err("runtime lacks table privileges".into()),
                Response::WrongSchema | Response::CheckViolation => {
                    return Err(
                        "unexpected database state or failed check during stock claim".into(),
                    );
                }
                Response::Rows(rows) => self.check_receipt(&rows)?,
            };
            return Ok((result, attempt));
        }
        Ok((Outcome::Exhausted, ATTEMPTS))
    }

    fn expect(self, cluster: &Cluster, expected: Outcome) -> Trial {
        verify(self.run(cluster, LIVE, |_| Ok(()))?, expected, 1)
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
        pairing: Pairing(2),
        operation: Operation(2),
        slot: Some(Slot(2)),
        ..TURNOUT
    };
    let result = other.run(cluster, LIVE, |attempt| {
        if attempt == 1 {
            TURNOUT.expect(cluster, Outcome::Applied)?;
        }
        Ok(())
    })?;
    verify(result, Outcome::Review, 2)?;
    TURNOUT.expect(cluster, Outcome::Replay)?;
    Claim {
        member: Member(2),
        ..TURNOUT
    }
    .expect(cluster, Outcome::Denied)?;
    Claim {
        pairing: Pairing(3),
        ..TURNOUT
    }
    .expect(cluster, Outcome::Review)?;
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
        LIVE,
        "SELECT reserved,revision FROM depot.lot
        WHERE inventory=1 AND article=3;",
        "0|0",
    )?;
    let request = Claim {
        member: Member(2),
        pairing: Pairing(2),
        slot: Some(Slot(4)),
        ..spare
    };
    let invalidate = "UPDATE depot.lot SET revision=revision WHERE inventory=1 AND article=3;";
    let blocked = spare.run(cluster, LIVE, |attempt| {
        if attempt == 1 {
            cluster.expect(LIVE, invalidate, "")?;
        }
        Ok(())
    })?;
    verify(blocked, Outcome::UniqueConflict, 2)?;
    let exhausted = request.run(cluster, LIVE, |_| cluster.expect(LIVE, invalidate, ""))?;
    verify(exhausted, Outcome::Exhausted, ATTEMPTS)?;
    let revoked = request.run(cluster, LIVE, |attempt| {
        if attempt == 1 {
            cluster.expect(
                LIVE,
                "DELETE FROM depot.permission WHERE inventory=1 AND member=2;",
                "",
            )?;
            cluster.expect(LIVE, invalidate, "")?;
        }
        Ok(())
    })?;
    verify(revoked, Outcome::Denied, 2)?;
    cluster.expect(
        LIVE,
        "SELECT count(*) FROM depot.movement JOIN depot.event
        USING (inventory, generation, pairing, operation);",
        "1",
    )
}

const RESERVE: Claim = Claim {
    article: Article(2),
    operation: Operation(4),
    reserved: 4,
    slot: None,
    ..TURNOUT
};
const INSTALL: Claim = Claim {
    pairing: Pairing(3),
    revision: Revision(1),
    reserved: -3,
    installed: 3,
    ..RESERVE
};

pub(super) fn split_lot(cluster: &Cluster) -> Trial {
    RESERVE.without_reply(cluster)?;
    INSTALL.expect(cluster, Outcome::Applied)?;
    INSTALL.expect(cluster, Outcome::Replay)
}

pub(super) fn check_replays(cluster: &Cluster) -> Trial {
    RESERVE.expect(cluster, Outcome::Replay)?;
    INSTALL.expect(cluster, Outcome::Replay)?;
    cluster.expect(
        LIVE,
        "UPDATE depot.pairing SET can_move = false
         WHERE inventory = 1 AND pairing = 3 RETURNING generation;",
        "1",
    )?;
    INSTALL.expect(cluster, Outcome::Denied)?;
    RESERVE.expect(cluster, Outcome::Replay)?;

    check_restored(cluster)
}

fn check_restored(cluster: &Cluster) -> Trial {
    let restored = Profile::Bundled.recovery_target();
    let retry = || TURNOUT.run(cluster, restored, |_| Ok(()));
    verify(retry()?, Outcome::Denied, 1)?;
    cluster.expect(
        restored,
        "INSERT INTO depot.pairing (inventory, generation, pairing, member, can_move)
         VALUES (1, 2, 1, 1, true);",
        "",
    )?;
    verify(retry()?, Outcome::Denied, 1)?;
    let fresh = Claim {
        generation: Generation(2),
        ..TURNOUT
    };
    verify(
        fresh.run(cluster, restored, |_| Ok(()))?,
        Outcome::Review,
        1,
    )
}
