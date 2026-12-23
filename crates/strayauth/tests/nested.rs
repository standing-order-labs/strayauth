//! A stray entry can have parts of its own. They have to travel with it.

mod common;

use soroban_sdk::{
    contract, contractclient, contractimpl, testutils::Address as _, Address, Env, IntoVal,
};
use strayauth::{Call, Probe, Report, Verdict};

#[contractclient(name = "Vault")]
#[allow(dead_code)] // Only the generated client is used.
trait VaultInterface {
    fn deposit(env: Env, from: Address, amount: i128) -> i128;
}

/// Deposits for the user and remembers who sent them. It never checks the user.
#[contract]
struct Router;

#[contractimpl]
impl Router {
    pub fn invest(env: Env, vault: Address, user: Address, referrer: Address) {
        Vault::new(&env, &vault).deposit(&user, &100);
        env.storage().persistent().set(&user, &referrer);
    }
}

fn invest(register: fn(&Env, &Address) -> Address) -> Report {
    Probe::new(
        move |env| common::vault(env, register),
        |env, s| {
            let router = env.register(Router, ());
            let args = (&s.vault, &s.user, Address::generate(env)).into_val(env);
            Call::new(env, &router, "invest", args).unwrap()
        },
    )
    .invariant("backed", common::backed)
    .run()
    .unwrap()
}

#[test]
fn a_whole_deposit_comes_loose_from_the_router_and_keeps_its_transfer() {
    let report = invest(common::tied);
    assert_eq!(report.findings.len(), 1);
    let finding = &report.findings[0];
    assert_eq!(finding.entry.root().unwrap().function(), "deposit");
    // The deposit worked, so its nested transfer was signed with it, and the shares are backed.
    assert_eq!(finding.verdict, Verdict::Detached);
    assert_eq!(
        finding.differences.len(),
        1,
        "only the referrer is missing: {:?}",
        finding.differences
    );
}

#[test]
fn a_transfer_two_calls_down_comes_loose_from_both() {
    let report = invest(common::loose);
    assert_eq!(report.findings.len(), 1);
    let finding = &report.findings[0];
    assert_eq!(finding.entry.root().unwrap().function(), "transfer");
    assert_eq!(finding.verdict, Verdict::Broken(vec!["backed".to_string()]));
}
