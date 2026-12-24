//! A probe sets up its ledger again for every replay. If that gives another ledger, a verdict means
//! nothing, and a stray entry can look refused.

mod common;

use soroban_sdk::{
    testutils::{Address as _, Ledger as _},
    token::TokenClient,
    Address, Env, IntoVal,
};
use std::cell::Cell;
use strayauth::{Call, Probe};

/// A deposit into a vault with a stray transfer. `change` may do something else in each run,
/// counted from 1, and says how much is deposited.
fn error(change: impl Fn(&Env, &common::Vault, u32) -> i128) -> String {
    let run = Cell::new(0);
    let probe = Probe::new(
        |env| {
            run.set(run.get() + 1);
            common::vault(env, common::loose)
        },
        |env, s| {
            let amount = change(env, s, run.get());
            Call::new(env, &s.vault, "deposit", (&s.user, amount).into_val(env)).unwrap()
        },
    );
    match probe.run() {
        Ok(report) => panic!("this is not a result:\n{report}"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn a_ledger_that_differs_in_the_replay_is_an_error() {
    // The first run records the call and the second confirms it. The replay is the third.
    let error = error(|env, s, run| {
        if run == 3 {
            let elsewhere = Address::generate(env);
            TokenClient::new(env, &s.token).transfer(&s.user, &elsewhere, &common::START);
        }
        100
    });
    assert!(error.contains("not repeatable"), "{error}");
    assert!(error.contains("Balance"), "{error}");
}

#[test]
fn another_call_in_a_later_run_is_an_error() {
    let error = error(|_, _, run| 100 + i128::from(run));
    assert!(error.contains("not repeatable"), "{error}");
    assert!(error.contains("the call"), "{error}");
}

#[test]
fn another_time_in_a_later_run_is_an_error() {
    let error = error(|env, _, run| {
        env.ledger().set_timestamp(u64::from(run));
        100
    });
    assert!(error.contains("not repeatable"), "{error}");
    assert!(error.contains("time"), "{error}");
}
