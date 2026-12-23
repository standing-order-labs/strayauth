//! Watched numbers show what a replay changed compared with the call the user meant to make.

mod common;

use strayauth::Watched;

fn watched(name: &str, before: i128, intended: i128, detached: i128) -> Watched {
    Watched {
        name: name.to_string(),
        before,
        intended,
        detached,
    }
}

#[test]
fn a_replay_takes_the_tokens_but_issues_no_shares() {
    let report = common::deposit(common::loose, 100)
        .watch("user tokens", |env, s| {
            common::balance(env, &s.token, &s.user)
        })
        .watch("user shares", |env, s| {
            vault_loose::VaultLooseClient::new(env, &s.vault).shares(&s.user)
        })
        .run()
        .unwrap();
    assert_eq!(
        report.findings[0].watched,
        [
            watched("user tokens", 1_000, 900, 900),
            watched("user shares", 0, 100, 0)
        ]
    );
}

#[test]
fn nothing_is_watched_when_nothing_was_submitted() {
    let report = common::deposit(common::tied, 100)
        .watch("one", |_, _| 1)
        .run()
        .unwrap();
    assert!(report.findings[0].watched.is_empty());
}
