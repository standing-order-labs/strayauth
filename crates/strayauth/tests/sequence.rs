//! An entry that is refused alone may work after an earlier stray entry was submitted.

use soroban_sdk::{
    contract, contractclient, contractimpl, testutils::Address as _, Address, Env, IntoVal,
};
use strayauth::{Call, Probe, Report, Verdict};

/// `take` works only once `allow` was called, the shape of an approval and a spend.
#[contract]
struct Gate;

#[contractimpl]
impl Gate {
    pub fn allow(env: Env, user: Address) {
        user.require_auth();
        env.storage().instance().set(&0_u32, &true);
    }

    pub fn take(env: Env, user: Address) {
        user.require_auth();
        assert!(env.storage().instance().has(&0_u32), "not allowed yet");
        env.storage().instance().set(&1_u32, &1_i128);
    }

    pub fn taken(env: Env) -> i128 {
        env.storage().instance().get(&1_u32).unwrap_or(0)
    }
}

#[contractclient(name = "Steps")]
#[allow(dead_code)] // Only the generated client is used.
trait StepsInterface {
    fn allow(env: Env, user: Address);
    fn take(env: Env, user: Address);
}

#[contract]
struct Wrapper;

#[contractimpl]
impl Wrapper {
    pub fn both(env: Env, gate: Address, user: Address) {
        let steps = Steps::new(&env, &gate);
        steps.allow(&user);
        steps.take(&user);
    }

    pub fn only_take(env: Env, gate: Address, user: Address, other: Address) {
        let steps = Steps::new(&env, &gate);
        env.storage().instance().set(&0_u32, &other);
        steps.allow(&user);
        steps.take(&other);
    }
}

fn run(function: &'static str) -> Report {
    Probe::new(
        |env| env.register(Gate, ()),
        move |env, gate| {
            let wrapper = env.register(Wrapper, ());
            let (a, b) = (Address::generate(env), Address::generate(env));
            let args = match function {
                "both" => (gate, a).into_val(env),
                _ => (gate, a, b).into_val(env),
            };
            Call::new(env, &wrapper, function, args).unwrap()
        },
    )
    .watch("taken", |env, gate| GateClient::new(env, gate).taken())
    .run()
    .unwrap()
}

#[test]
fn a_spend_that_needs_an_approval_is_found() {
    let report = run("both");
    assert_eq!(report.findings.len(), 2);
    let [allow, take] = &report.findings[..] else {
        panic!("two entries expected")
    };
    assert_eq!((&allow.verdict, allow.after.len()), (&Verdict::Detached, 0));
    assert_eq!(take.verdict, Verdict::Detached);
    assert_eq!(take.after, [0]);
    assert_eq!(take.watched[0].detached, 1);
    assert!(report
        .to_string()
        .contains("after 1 earlier stray entry went first"));
}

#[test]
fn entries_of_two_people_combine() {
    let report = run("only_take");
    let take = &report.findings[1];
    assert_ne!(take.entry.authorizer, report.findings[0].entry.authorizer);
    assert_eq!(take.after, [0]);
}
