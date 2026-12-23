//! Entries that authorize creating a contract are reported and never replayed.

use soroban_sdk::{
    contract, contractimpl, testutils::Address as _, Address, BytesN, ContractExecutable, Env,
    IntoVal,
};
use strayauth::{Call, Probe, Skip, Verdict};

const WASM: &[u8] = include_bytes!("../../strayauth-cli/tests/fixtures/vault_loose.wasm");

/// Deploys a vault from the user's address without checking the user first.
#[contract]
struct Factory;

#[contractimpl]
impl Factory {
    pub fn create(env: Env, user: Address, wasm: BytesN<32>, token: Address) -> Address {
        env.deployer()
            .with_address(user, wasm.clone())
            .deploy_contract(ContractExecutable::Wasm(wasm), (token,))
    }
}

fn factory<'a>() -> Probe<'a, (Address, Address, BytesN<32>)> {
    Probe::new(
        |env| {
            let wasm = env.deployer().upload_contract_wasm(WASM);
            (env.register(Factory, ()), Address::generate(env), wasm)
        },
        |env, (factory, user, wasm)| {
            let args = (user, wasm, Address::generate(env)).into_val(env);
            Call::new(env, factory, "create", args).unwrap()
        },
    )
}

#[test]
fn a_stray_creation_is_skipped_and_not_called_clean() {
    let report = factory().run().unwrap();
    assert_eq!(report.findings.len(), 1);
    assert_eq!(report.findings[0].verdict, Verdict::Skipped(Skip::Creation));
    assert_eq!(report.skipped().count(), 1);
    assert!(report.to_string().contains("SKIPPED"));
}

#[test]
#[should_panic(expected = "not shown to be tied")]
fn the_strict_assertion_fails_on_a_skipped_entry() {
    factory().run().unwrap().assert_no_stray_auth();
}

#[test]
#[should_panic(expected = "were not checked")]
fn the_loose_assertion_fails_on_a_skipped_entry() {
    factory().run().unwrap().assert_unbroken();
}
