//! A swap has two signers. Either one could take the other's side and leave out their own.

mod common;

use soroban_sdk::{testutils::Address as _, token::StellarAssetClient, Address, Env, IntoVal};
use strayauth::{Call, Probe, Report};
use swap_loose::{Side, SwapLoose};
use swap_tied::SwapTied;

fn side(env: &Env, amount: i128) -> Side {
    let who = Address::generate(env);
    let token = env
        .register_stellar_asset_contract_v2(Address::generate(env))
        .address();
    StellarAssetClient::new(env, &token).mint(&who, &1_000);
    Side { who, token, amount }
}

fn probe(register: fn(&Env) -> Address) -> Report {
    Probe::new(
        |env| (side(env, 100), side(env, 7)),
        move |env, (a, b)| {
            let args = (a.clone(), b.clone()).into_val(env);
            Call::new(env, &register(env), "swap", args).unwrap()
        },
    )
    .invariant("nobody pays without being paid", |env, (a, b)| {
        let received = |from: &Side, to: &Side| common::balance(env, &from.token, &to.who) > 0;
        received(a, b) == received(b, a)
    })
    .run()
    .unwrap()
}

#[test]
fn either_side_of_the_loose_swap_can_be_taken_alone() {
    let report = probe(|env| env.register(SwapLoose, ()));
    assert_eq!(report.findings.len(), 2);
    assert_eq!(report.broken().count(), 2);
}

#[test]
fn the_tied_swap_is_clean() {
    probe(|env| env.register(SwapTied, ())).assert_no_stray_auth();
}
