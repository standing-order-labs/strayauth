//! Compare the probe with a simple model over random call chains.
//!
//! A chain is a list of contracts that call each other in order. Each one may or may not check
//! the user. The model: the user signs one entry, starting at the first contract that checks.

use proptest::prelude::*;
use soroban_sdk::{
    contract, contractclient, contractimpl, testutils::Address as _, Address, Env, IntoVal, Vec,
};
use strayauth::{Call, Probe, Verdict};

#[contract]
struct Link;

#[contractclient(name = "NextClient")]
#[allow(dead_code)] // Only the generated client is used.
trait Next {
    fn go(env: Env, user: Address, checks: Vec<bool>, rest: Vec<Address>);
}

#[contractimpl]
impl Link {
    /// Check the user if the first flag says so, then call the next contract with the remainder.
    pub fn go(env: Env, user: Address, checks: Vec<bool>, rest: Vec<Address>) {
        if checks.get(0) == Some(true) {
            user.require_auth();
        }
        if let Some(next) = rest.get(0) {
            NextClient::new(&env, &next).go(&user, &checks.slice(1..), &rest.slice(1..));
        }
    }
}

fn probe<'a>(checks: std::vec::Vec<bool>) -> Probe<'a, ()> {
    Probe::new(
        |_| (),
        move |env, _| {
            let links: std::vec::Vec<Address> =
                checks.iter().map(|_| env.register(Link, ())).collect();
            let flags = Vec::from_slice(env, &checks);
            let rest = Vec::from_slice(env, &links[1..]);
            let args = (Address::generate(env), flags, rest).into_val(env);
            Call::new(env, &links[0], "go", args).unwrap()
        },
    )
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 48, failure_persistence: None, ..Default::default() })]

    #[test]
    fn the_entry_starts_at_the_first_contract_that_checks(
        checks in prop::collection::vec(any::<bool>(), 1..6)
    ) {
        let report = probe(checks.clone()).run().unwrap();
        match checks.iter().position(|checked| *checked) {
            None => prop_assert!(report.findings.is_empty()),
            Some(0) => {
                prop_assert_eq!(report.findings.len(), 1);
                prop_assert_eq!(&report.findings[0].verdict, &Verdict::Tied);
            }
            Some(_) => {
                prop_assert_eq!(report.findings.len(), 1);
                prop_assert_eq!(&report.findings[0].verdict, &Verdict::Detached);
                prop_assert_eq!(report.findings[0].call_still_works, Some(false));
            }
        }
    }
}
