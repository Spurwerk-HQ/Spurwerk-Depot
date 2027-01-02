// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Restricted peer identity and statement boundaries.

use super::Login;
use crate::Trial;

pub(super) const IDENTITY: &str =
    "SELECT session_user, current_user, system_user, current_setting('is_superuser');";

pub(super) fn verify(
    mut next: impl FnMut() -> Trial<String>,
    login: Login,
    expected: &[&str],
) -> Trial {
    for row in expected {
        if next()? != *row {
            return Err("unexpected query result before peer check".into());
        }
    }
    let role = login.role();
    let identity = format!("{role}|{role}|peer:postgres|off");
    if next()? != identity {
        return Err("expected a restricted peer login".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::Trial;
    use crate::session::Login;

    fn replies(output: &str) -> impl FnMut() -> Trial<String> {
        let mut lines = output.lines();
        move || {
            lines
                .next()
                .map(str::to_owned)
                .ok_or_else(|| "session ended before the expected result (exit code: 3)".into())
        }
    }

    const OWNER: &str = "depot_owner|depot_owner|peer:postgres|off\n";

    #[test]
    fn requires_exact_output_before_the_peer_row() {
        for prefix in ["", "f\n", "t \n", "t\nt\n", "t\n\n"] {
            let output = format!("{prefix}{OWNER}");
            assert!(
                super::verify(replies(&output), Login::Migration, &["t"]).is_err(),
                "unexpected prefix accepted {prefix:?}"
            );
        }
        let output = format!("t\n{OWNER}");
        assert!(super::verify(replies(&output), Login::Migration, &[]).is_err());
        super::verify(replies(&output), Login::Migration, &["t"])
            .expect("one positive rollback check and the owner identity");
    }

    #[test]
    fn distinguishes_a_missing_reply_from_an_unexpected_peer() {
        for output in ["", "t\n"] {
            let error = super::verify(replies(output), Login::Migration, &["t"])
                .expect_err("missing reply must preserve the session error");
            assert_eq!(
                error.to_string(),
                "session ended before the expected result (exit code: 3)"
            );
        }
        let error = super::verify(replies(OWNER), Login::Runtime, &[])
            .expect_err("owner cannot stand in for runtime");
        assert_eq!(error.to_string(), "expected a restricted peer login");
    }

    #[test]
    fn leaves_the_following_reply_unread() {
        let output = format!("{OWNER}next\n");
        let mut next = replies(&output);
        super::verify(&mut next, Login::Migration, &[]).expect("owner identity");
        assert_eq!(next().expect("next query result"), "next");
    }
}
