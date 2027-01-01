// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Confirms removal of the exact disposable database container.

use std::process::Command;
use std::time::Duration;

use crate::Trial;
use crate::engine::Engine;

const POLL_DELAY: Duration = Duration::from_millis(100);
const MAX_POLLS: usize = 30;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Presence {
    Present,
    Absent,
}

fn listing(engine: Engine, id: &str) -> Command {
    let mut command = engine.command();
    command.args(["ps", "--all", "--quiet", "--no-trunc", "--filter"]);
    command.arg(format!("id={id}"));
    command
}

pub(super) fn confirm(engine: Engine, id: &str, action: impl FnOnce() -> Trial) -> Trial {
    let mut query = listing(engine, id);
    remove(
        || {
            let result = query.output()?;
            if !result.status.success() {
                return Err("database container lookup failed".into());
            }
            presence(&result.stdout, id)
        },
        action,
        POLL_DELAY,
    )
}

fn presence(output: &[u8], id: &str) -> Trial<Presence> {
    if output.is_empty() {
        return Ok(Presence::Absent);
    }
    let full = output
        .strip_suffix(b"\n")
        .ok_or("incomplete container lookup")?;
    if full.strip_suffix(b"\r").unwrap_or(full) != id.as_bytes() {
        return Err("unexpected database container lookup".into());
    }
    Ok(Presence::Present)
}

fn remove(
    mut lookup: impl FnMut() -> Trial<Presence>,
    action: impl FnOnce() -> Trial,
    delay: Duration,
) -> Trial {
    // An empty result only proves removal if this filter found the container before.
    let before = lookup().and_then(|state| match state {
        Presence::Present => Ok(()),
        Presence::Absent => Err("database container missing before cleanup".into()),
    });
    crate::with_cleanup(before, action())?;
    for attempt in 0..MAX_POLLS {
        if attempt != 0 {
            std::thread::sleep(delay);
        }
        if lookup()? == Presence::Absent {
            return Ok(());
        }
    }
    Err("database container still present after cleanup".into())
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::time::Duration;

    use super::{Engine, MAX_POLLS, Presence, listing, presence, remove};
    use Presence::{Absent, Present};

    const ID: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    #[test]
    fn filter_includes_stopped_containers_and_requests_full_ids() {
        for engine in [Engine::Docker, Engine::RootlessPodman] {
            let query = listing(engine, ID);
            assert!(query.get_args().skip_while(|arg| *arg != "ps").eq([
                "ps",
                "--all",
                "--quiet",
                "--no-trunc",
                "--filter",
                &format!("id={ID}"),
            ]));
        }
    }

    #[test]
    fn require_empty_output_or_the_single_requested_id() {
        assert_eq!(presence(b"", ID).unwrap(), Absent);
        for ending in ["\n", "\r\n"] {
            assert_eq!(
                presence(format!("{ID}{ending}").as_bytes(), ID).unwrap(),
                Present
            );
        }
        for output in [
            "\n",
            ID,
            "0123456789ab\n",
            &format!("{ID}\n{ID}\n"),
            &format!("{}\n", "a".repeat(64)),
        ] {
            assert!(presence(output.as_bytes(), ID).is_err());
        }
    }

    #[test]
    fn confirm_the_filter_before_stopping_and_allow_delayed_removal() {
        let stopped = Cell::new(false);
        let mut reports = [Present, Present, Absent].into_iter();
        remove(
            || {
                assert_eq!(stopped.get(), reports.len() < 3);
                Ok(reports.next().unwrap())
            },
            || {
                stopped.set(true);
                Ok(())
            },
            Duration::ZERO,
        )
        .unwrap();
        assert_eq!(reports.len(), 0);
    }

    #[test]
    fn a_successful_stop_does_not_prove_removal() {
        let mut polls = 0;
        assert!(
            remove(
                || {
                    polls += 1;
                    Ok(Present)
                },
                || Ok(()),
                Duration::ZERO
            )
            .is_err()
        );
        assert_eq!(polls, MAX_POLLS + 1);
    }

    #[test]
    fn failed_observations_do_not_skip_cleanup_or_prove_absence() {
        for first in [Ok(Absent), Err("no connection".into()), Ok(Present)] {
            let mut reports = [first, Err("engine error".into())].into_iter();
            let mut stopped = false;
            let result = remove(
                || reports.next().unwrap(),
                || {
                    stopped = true;
                    Ok(())
                },
                Duration::ZERO,
            );
            assert!(stopped);
            assert!(result.is_err());
        }
    }

    #[test]
    fn a_failed_stop_still_fails_the_trial() {
        for first in [Ok(Present), Err("lookup failed".into())] {
            let mut reports = [first].into_iter();
            let error = remove(
                || reports.next().unwrap(),
                || Err("stop failed".into()),
                Duration::ZERO,
            )
            .unwrap_err();
            assert!(error.to_string().contains("stop failed"));
        }
    }
}
