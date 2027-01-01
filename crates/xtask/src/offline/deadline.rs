// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Host deadline shared by installed probes and supervised previews.

use std::io::PipeWriter;
use std::process::{Child, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use super::{Engine, checked, finish};
use crate::CheckResult;

pub(super) const CASE_LIMIT: Duration = Duration::from_secs(120);
const POLL: Duration = Duration::from_millis(25);

/// Runs one already inspected container and stops that ID if it stalls.
pub(super) fn attach(
    engine: Engine,
    id: &str,
    budget: Duration,
    capture: Option<PipeWriter>,
) -> CheckResult<Outcome> {
    let (stdout, stderr) = match capture {
        Some(writer) => (Stdio::from(writer), Stdio::null()),
        None => (Stdio::inherit(), Stdio::inherit()),
    };
    let started = Instant::now();
    let mut child = engine
        .command()
        .args(["start", "--attach", id])
        .stdin(Stdio::null())
        .stdout(stdout)
        .stderr(stderr)
        .spawn()?;
    match observe(&mut child, started, budget) {
        Ok(Outcome::Stalled) => {
            stop(engine, id, &mut child)?;
            Ok(Outcome::Stalled)
        }
        Ok(outcome) => Ok(outcome),
        Err(error) => finish(Err(error), stop(engine, id, &mut child)),
    }
}

fn stop(engine: Engine, id: &str, child: &mut Child) -> CheckResult {
    let killed = checked(engine.command().args(["kill", "--signal=KILL", id]));
    let killed = match killed {
        Ok(stopped) => stopped,
        Err(error) => {
            let detached = child.kill().and_then(|()| child.wait()).map(|_| ());
            return finish(Err(error), detached.map_err(Into::into));
        }
    };
    let status = child.wait()?;
    if killed != id || status.success() {
        return Err("unconfirmed trial termination".into());
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Outcome {
    Running,
    Complete,
    Late,
    Failed,
    Stalled,
}

fn classify(elapsed: Duration, budget: Duration, success: Option<bool>) -> Outcome {
    match success {
        Some(_) if elapsed >= budget => Outcome::Late,
        Some(true) => Outcome::Complete,
        Some(false) => Outcome::Failed,
        None if elapsed >= budget => Outcome::Stalled,
        None => Outcome::Running,
    }
}

fn observe(child: &mut Child, started: Instant, budget: Duration) -> CheckResult<Outcome> {
    loop {
        let status = child.try_wait()?.map(|status| status.success());
        let elapsed = started.elapsed();
        let outcome = classify(elapsed, budget, status);
        if outcome != Outcome::Running {
            return Ok(outcome);
        }
        thread::sleep(POLL.min(budget.saturating_sub(elapsed)));
    }
}

#[cfg(test)]
mod tests {
    use super::{Duration, Outcome, classify};

    #[test]
    fn the_deadline_is_exclusive_even_when_the_child_exits() {
        let budget = Duration::from_secs(120);
        assert_eq!(
            classify(
                budget.checked_sub(Duration::from_nanos(1)).unwrap(),
                budget,
                Some(true)
            ),
            Outcome::Complete
        );
        assert_eq!(classify(budget, budget, Some(true)), Outcome::Late);
        assert_eq!(classify(budget, budget, None), Outcome::Stalled);
        assert_eq!(classify(Duration::ZERO, budget, None), Outcome::Running);
        assert_eq!(
            classify(Duration::ZERO, budget, Some(false)),
            Outcome::Failed
        );
    }
}
