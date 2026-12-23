//! Replays: does an entry work without the call it was signed for?

mod common;

use soroban_sdk::xdr::{LedgerEntryData, ScVal};
use soroban_sdk::{contract, contractimpl, testutils::Address as _, Address, Env, IntoVal};
use strayauth::{Call, Probe, Verdict};

#[test]
fn the_loose_vault_transfer_goes_through_alone() {
    let report = common::deposit(common::loose, 100).run().unwrap();
    assert_eq!(report.findings.len(), 1);
    assert_eq!(report.findings[0].verdict, Verdict::Detached);
    assert_eq!(report.detached().count(), 1);
}

#[test]
fn the_tied_vault_has_nothing_to_submit() {
    let report = common::deposit(common::tied, 100).run().unwrap();
    assert_eq!(report.findings[0].verdict, Verdict::Tied);
    assert_eq!(report.detached().count(), 0);
}

#[test]
fn a_replay_uses_up_the_signature_the_real_deposit_needed() {
    let report = common::deposit(common::loose, 100).run().unwrap();
    assert_eq!(report.findings[0].call_still_works, Some(false));
}

#[test]
fn the_real_call_is_not_retried_when_nothing_was_replayed() {
    let report = common::deposit(common::tied, 100).run().unwrap();
    assert_eq!(report.findings[0].call_still_works, None);
}

/// An inner contract that only its known front contract may call.
#[contract]
struct Ledger;

#[contractimpl]
impl Ledger {
    pub fn __constructor(env: Env, front: Address) {
        env.storage().instance().set(&0_u32, &front);
    }

    pub fn spend(env: Env, user: Address) {
        let front: Address = env.storage().instance().get(&0_u32).unwrap();
        front.require_auth();
        user.require_auth();
    }
}

#[contract]
struct Front;

#[contractimpl]
impl Front {
    pub fn spend(env: Env, ledger: Address, user: Address) {
        LedgerClient::new(&env, &ledger).spend(&user);
    }
}

#[test]
fn an_inner_call_that_checks_its_caller_is_refused() {
    let probe = Probe::new(
        |env| {
            let front = env.register(Front, ());
            let ledger = env.register(Ledger, (front.clone(),));
            (front, ledger, Address::generate(env))
        },
        |env, (front, ledger, user)| {
            Call::new(env, front, "spend", (ledger, user).into_val(env)).unwrap()
        },
    );
    let report = probe.run().unwrap();
    assert_eq!(report.findings.len(), 1);
    assert!(
        matches!(report.findings[0].verdict, Verdict::Refused(_)),
        "got {:?}",
        report.findings[0].verdict
    );
}

#[test]
fn a_contract_deployed_by_the_call_closure_also_exists_during_replays() {
    let probe = Probe::new(
        |env| (Address::generate(env), env.register(rewards::Rewards, ())),
        |env, (who, rewards)| {
            let batcher = env.register(batcher::Batcher, ());
            let claimers = soroban_sdk::vec![env, who.clone()];
            Call::new(
                env,
                &batcher,
                "claim_many",
                (rewards, claimers).into_val(env),
            )
            .unwrap()
        },
    )
    .watch("batcher deployed", |env, (_, _)| {
        let snapshot = env.to_ledger_snapshot();
        let deployed = snapshot.ledger_entries.iter().filter(|(_, (entry, _))| {
            matches!(&entry.data, LedgerEntryData::ContractData(d)
                if d.key == ScVal::LedgerKeyContractInstance)
        });
        deployed.count() as i128
    });
    let report = probe.run().unwrap();
    let count = &report.findings[0].watched[0];
    assert_eq!(count.detached, count.intended);
}
