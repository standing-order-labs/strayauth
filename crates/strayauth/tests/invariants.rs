//! Invariants separate a harmless detached call from a harmful one.

mod common;

use strayauth::{ProbeError, Verdict};

#[test]
fn a_detached_transfer_breaks_the_backing_of_shares() {
    let report = common::deposit(common::loose, 100)
        .invariant("backed", common::backed)
        .run()
        .unwrap();
    assert_eq!(
        report.findings[0].verdict,
        Verdict::Broken(vec!["backed".to_string()])
    );
    assert_eq!(report.broken().count(), 1);
    assert_eq!(report.detached().count(), 1);
}

#[test]
fn an_invariant_that_still_holds_leaves_the_verdict_at_detached() {
    let report = common::deposit(common::loose, 100)
        .invariant("tokens are conserved", |env, s| {
            common::balance(env, &s.token, &s.user) + common::balance(env, &s.token, &s.vault)
                == common::START
        })
        .run()
        .unwrap();
    assert_eq!(report.findings[0].verdict, Verdict::Detached);
    assert_eq!(report.broken().count(), 0);
}

#[test]
fn only_broken_invariants_are_named() {
    let report = common::deposit(common::loose, 100)
        .invariant("always", |_, _| true)
        .invariant("backed", common::backed)
        .run()
        .unwrap();
    assert_eq!(
        report.findings[0].verdict,
        Verdict::Broken(vec!["backed".to_string()])
    );
}

#[test]
fn an_invariant_that_is_false_from_the_start_is_an_error() {
    let error = common::deposit(common::loose, 100)
        .invariant("never", |_, _| false)
        .run()
        .unwrap_err();
    assert_eq!(
        error,
        ProbeError::InvariantNeverHeld {
            name: "never".to_string(),
            after_call: false,
        }
    );
    assert!(error.to_string().contains("before the call"), "{error}");
}

#[test]
fn an_invariant_that_the_call_itself_breaks_is_an_error() {
    let error = common::deposit(common::loose, 100)
        .invariant("vault stays empty", |env, s| {
            common::balance(env, &s.token, &s.vault) == 0
        })
        .run()
        .unwrap_err();
    assert_eq!(
        error,
        ProbeError::InvariantNeverHeld {
            name: "vault stays empty".to_string(),
            after_call: true,
        }
    );
    assert!(error.to_string().contains("after the call"), "{error}");
}
