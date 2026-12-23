//! The specimens in `contracts/`, probed the way their authors would.

mod common;

use batcher::Batcher;
use checkout_loose::{CheckoutLoose, CheckoutLooseClient};
use checkout_tied::CheckoutTied;
use rewards::{Rewards, RewardsClient, REWARD};
use soroban_sdk::{testutils::Address as _, token::StellarAssetClient, vec, Address, Env, IntoVal};
use strayauth::{Call, Probe, Verdict};

struct Shop {
    buyer: Address,
    merchant: Address,
    token: Address,
    shop: Address,
}

fn checkout<'a>(register: fn(&Env, (Address, Address)) -> Address) -> Probe<'a, Shop> {
    Probe::new(
        move |env| {
            let (buyer, merchant) = (Address::generate(env), Address::generate(env));
            let token = env
                .register_stellar_asset_contract_v2(Address::generate(env))
                .address();
            StellarAssetClient::new(env, &token).mint(&buyer, &1_000);
            let shop = register(env, (token.clone(), merchant.clone()));
            // Both checkouts share one interface, so one client serves both.
            CheckoutLooseClient::new(env, &shop).open(&7, &250);
            Shop {
                buyer,
                merchant,
                token,
                shop,
            }
        },
        |env, s| Call::new(env, &s.shop, "pay", (&s.buyer, 7_u64).into_val(env)).unwrap(),
    )
    .invariant("money received means the order is paid", |env, s| {
        let received = common::balance(env, &s.token, &s.merchant) > 0;
        received == CheckoutLooseClient::new(env, &s.shop).is_paid(&7)
    })
}

#[test]
fn the_loose_checkout_takes_money_without_marking_the_order_paid() {
    let report = checkout(|env, args| env.register(CheckoutLoose, args))
        .run()
        .unwrap();
    assert_eq!(report.broken().count(), 1);
    assert_eq!(report.findings[0].call_still_works, Some(false));
}

#[test]
fn the_tied_checkout_is_clean() {
    checkout(|env, args| env.register(CheckoutTied, args))
        .run()
        .unwrap()
        .assert_no_stray_auth();
}

#[test]
fn a_batch_of_claims_comes_apart_without_harm() {
    let probe = Probe::new(
        |env| {
            let people = [Address::generate(env), Address::generate(env)];
            (env.register(Batcher, ()), env.register(Rewards, ()), people)
        },
        |env, (batcher, rewards, [a, b])| {
            let claimers = vec![env, a.clone(), b.clone()];
            Call::new(
                env,
                batcher,
                "claim_many",
                (rewards, claimers).into_val(env),
            )
            .unwrap()
        },
    )
    .invariant(
        "nobody holds more than one reward",
        |env, (_, rewards, people)| {
            let client = RewardsClient::new(env, rewards);
            people.iter().all(|who| client.points(who) <= REWARD)
        },
    );
    let report = probe.run().unwrap();
    assert_eq!(report.findings.len(), 2, "one entry for each claimer");
    assert!(report
        .findings
        .iter()
        .all(|f| f.verdict == Verdict::Detached));
    assert!(report
        .findings
        .iter()
        .all(|f| f.call_still_works == Some(false)));
    report.assert_unbroken();
}
