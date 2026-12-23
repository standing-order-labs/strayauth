//! Contracts that misbehave. None of them may turn into a clean result or stop the test run.

use soroban_sdk::{
    contract, contractclient, contractimpl, testutils::Address as _, Address, Env, IntoVal,
};
use strayauth::{Call, Probe, ProbeError, Report, Skip, Verdict};

#[contractclient(name = "InnerClient")]
#[allow(dead_code)] // Only the generated client is used.
trait Inner {
    fn act(env: Env, user: Address);
}

/// Calls the inner contract without checking the user.
#[contract]
struct Outer;

#[contractimpl]
impl Outer {
    pub fn act(env: Env, inner: Address, user: Address) {
        InnerClient::new(&env, &inner).act(&user);
    }

    pub fn act_twice(env: Env, inner: Address, user: Address) {
        let client = InnerClient::new(&env, &inner);
        client.act(&user);
        client.act(&user);
    }
}

fn run(function: &'static str, register: fn(&Env) -> Address) -> Result<Report, ProbeError> {
    Probe::new(
        move |env| {
            (
                env.register(Outer, ()),
                register(env),
                Address::generate(env),
            )
        },
        move |env, (outer, inner, user)| {
            Call::new(env, outer, function, (inner, user).into_val(env)).unwrap()
        },
    )
    .run()
}

#[contract]
struct Traps;

#[contractimpl]
impl Traps {
    pub fn act(_env: Env, user: Address) {
        user.require_auth();
        panic!("always");
    }
}

#[test]
fn a_contract_that_always_traps_is_an_error() {
    let result = run("act", |env| env.register(Traps, ()));
    assert!(
        matches!(result, Err(ProbeError::CallFailed(_))),
        "{result:?}"
    );
}

#[contract]
struct Plain;

#[contractimpl]
impl Plain {
    pub fn act(_env: Env, user: Address) {
        user.require_auth();
    }
}

#[test]
fn a_missing_function_is_an_error() {
    let result = run("no_such_function", |env| env.register(Plain, ()));
    assert!(
        matches!(result, Err(ProbeError::CallFailed(_))),
        "{result:?}"
    );
}

#[test]
fn a_missing_contract_is_an_error() {
    let result = run("act", Address::generate);
    assert!(
        matches!(result, Err(ProbeError::CallFailed(_))),
        "{result:?}"
    );
}

#[test]
fn the_same_inner_call_twice_gives_two_entries_that_both_detach() {
    let report = run("act_twice", |env| env.register(Plain, ())).unwrap();
    assert_eq!(report.findings.len(), 2);
    assert!(report
        .findings
        .iter()
        .all(|f| f.verdict == Verdict::Detached));
}

/// Succeeds only once.
#[contract]
struct Once;

#[contractimpl]
impl Once {
    pub fn act(env: Env, user: Address) {
        user.require_auth();
        assert!(!env.storage().instance().has(&0_u32), "already done");
        env.storage().instance().set(&0_u32, &true);
    }
}

#[test]
fn a_one_time_action_is_used_up_by_the_replay() {
    let report = run("act", |env| env.register(Once, ())).unwrap();
    assert_eq!(report.findings[0].verdict, Verdict::Detached);
    assert_eq!(report.findings[0].call_still_works, Some(false));
}

/// Loops until the host stops it.
#[contract]
struct Spins;

#[contractimpl]
impl Spins {
    pub fn act(env: Env, user: Address) {
        user.require_auth();
        let mut n = 0_u64;
        while env.ledger().sequence() < u32::MAX {
            n = n.wrapping_add(1);
            env.storage().instance().set(&0_u32, &n);
        }
    }
}

#[test]
fn a_contract_that_never_ends_is_stopped_by_the_budget() {
    let result = run("act", |env| env.register(Spins, ()));
    assert!(
        matches!(result, Err(ProbeError::CallFailed(_))),
        "{result:?}"
    );
}

/// Quick inside the outer call, endless when called directly.
#[contract]
struct SpinsAlone;

#[contractimpl]
impl SpinsAlone {
    pub fn prepare(env: Env) {
        env.storage().instance().set(&0_u32, &true);
    }

    pub fn act(env: Env, user: Address) {
        user.require_auth();
        while !env.storage().instance().has(&0_u32) {}
        env.storage().instance().remove(&0_u32);
    }
}

#[contractclient(name = "PreparedClient")]
#[allow(dead_code)] // Only the generated client is used.
trait Prepared {
    fn prepare(env: Env);
    fn act(env: Env, user: Address);
}

#[contract]
struct Prepares;

#[contractimpl]
impl Prepares {
    pub fn act(env: Env, inner: Address, user: Address) {
        let client = PreparedClient::new(&env, &inner);
        client.prepare();
        client.act(&user);
    }
}

#[test]
fn a_replay_that_never_ends_is_not_called_refused() {
    let report = Probe::new(
        |env| {
            (
                env.register(Prepares, ()),
                env.register(SpinsAlone, ()),
                Address::generate(env),
            )
        },
        |env, (outer, inner, user)| {
            Call::new(env, outer, "act", (inner, user).into_val(env)).unwrap()
        },
    )
    .run()
    .unwrap();
    assert_eq!(
        report.findings[0].verdict,
        Verdict::Skipped(Skip::Exhausted)
    );
}
