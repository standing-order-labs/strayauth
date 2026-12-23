//! Classic `G...` accounts need a real signature. These tests sign with a test key that replaces
//! the account's signers inside the test ledger.

use batcher::Batcher;
use rewards::{Rewards, RewardsClient, REWARD};
use soroban_sdk::{testutils::Address as _, vec, Address, Env, IntoVal};
use strayauth::{Call, Probe, ProbeError, Unsupported, Verdict};

type Scenario = (Address, Address, Address);

fn claim<'a>(who: fn(&Env) -> Address) -> Probe<'a, Scenario> {
    Probe::new(
        move |env| {
            (
                env.register(Batcher, ()),
                env.register(Rewards, ()),
                who(env),
            )
        },
        |env, (batcher, rewards, who)| {
            let claimers = vec![env, who.clone()];
            Call::new(
                env,
                batcher,
                "claim_many",
                (rewards, claimers).into_val(env),
            )
            .unwrap()
        },
    )
    .watch("points", |env, (_, rewards, who)| {
        RewardsClient::new(env, rewards).points(who)
    })
}

/// The SDK creates a real account entry for the issuer of a test token.
fn account(env: &Env) -> Address {
    env.register_stellar_asset_contract_v2(Address::generate(env))
        .issuer()
        .address()
}

/// An address with no account entry behind it.
fn missing(env: &Env) -> Address {
    Address::from_str(
        env,
        "GAAZI4TCR3TY5OJHCTJC2A4QSY6CJWJH5IAJTGKIN2ER7LBNVKOCCWN7",
    )
}

#[test]
fn an_entry_signed_by_a_classic_account_is_replayed() {
    let report = claim(account).run().unwrap();
    assert_eq!(report.findings.len(), 1);
    assert!(report.findings[0]
        .entry
        .authorizer
        .to_string()
        .starts_with('G'));
    assert_eq!(report.findings[0].verdict, Verdict::Detached);
    assert_eq!(report.findings[0].watched[0].detached, REWARD);
    assert_eq!(report.findings[0].call_still_works, Some(false));
}

#[test]
fn an_account_that_does_not_exist_is_reported() {
    let error = claim(missing).run().unwrap_err();
    assert!(
        matches!(
            error,
            ProbeError::Unsupported(_, Unsupported::MissingAccount)
        ),
        "got {error:?}"
    );
}
