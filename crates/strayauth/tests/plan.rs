//! An approval that comes loose moves no money at once. The author has to say what is wrong with it.

use plan_loose::{PlanLoose, PlanLooseClient};
use plan_tied::{PlanTied, PlanTiedClient};
use soroban_sdk::{
    testutils::{Address as _, MockAuth, MockAuthInvoke},
    token::{StellarAssetClient, TokenClient},
    Address, Env, IntoVal,
};
use strayauth::{Call, Probe, Verdict};

struct Scene {
    who: Address,
    token: Address,
    plans: Address,
}

fn scene(env: &Env, register: fn(&Env, &Address) -> Address) -> Scene {
    let who = Address::generate(env);
    let token = env
        .register_stellar_asset_contract_v2(Address::generate(env))
        .address();
    StellarAssetClient::new(env, &token).mint(&who, &1_000);
    let plans = register(env, &token);
    Scene { who, token, plans }
}

fn loose(env: &Env, token: &Address) -> Address {
    env.register(PlanLoose, (token.clone(), Address::generate(env)))
}

fn tied(env: &Env, token: &Address) -> Address {
    env.register(PlanTied, (token.clone(), Address::generate(env)))
}

fn allowance(env: &Env, s: &Scene) -> i128 {
    TokenClient::new(env, &s.token).allowance(&s.who, &s.plans)
}

fn join<'a>(register: fn(&Env, &Address) -> Address) -> Probe<'a, Scene> {
    Probe::new(
        move |env| scene(env, register),
        |env, s| {
            let args = (s.who.clone(), 100_i128, 500_u32).into_val(env);
            Call::new(env, &s.plans, "join", args).unwrap()
        },
    )
}

#[test]
fn an_approval_without_a_plan_breaks_an_invariant_about_approvals() {
    let report = join(loose)
        .invariant("an approval comes with a plan", |env, s| {
            let has_plan = PlanLooseClient::new(env, &s.plans).plan(&s.who).is_some();
            has_plan || allowance(env, s) == 0
        })
        .run()
        .unwrap();
    assert_eq!(report.findings.len(), 1);
    assert_eq!(
        report.findings[0].verdict,
        Verdict::Broken(vec!["an approval comes with a plan".to_string()])
    );
}

#[test]
fn an_invariant_about_balances_misses_it_but_the_finding_stays() {
    let report = join(loose)
        .invariant("the payer keeps the money", |env, s| {
            TokenClient::new(env, &s.token).balance(&s.who) == 1_000
        })
        .run()
        .unwrap();
    assert_eq!(report.findings[0].verdict, Verdict::Detached);
}

#[test]
fn the_tied_plan_is_clean() {
    let report = join(tied)
        .invariant("an approval comes with a plan", |env, s| {
            let has_plan = PlanTiedClient::new(env, &s.plans).plan(&s.who).is_some();
            has_plan || allowance(env, s) == 0
        })
        .run()
        .unwrap();
    report.assert_no_stray_auth();
}

/// Not something a probe looks for. The limitations page describes it, and this shows it is so.
#[test]
fn a_stray_entry_leaves_the_outer_arguments_unsigned() {
    let submit = |register: fn(&Env, &Address) -> Address, tied: bool, every: u32| {
        let env = Env::default();
        env.mock_all_auths(); // For minting. Replaced below.
        let s = scene(&env, register);
        let until = env.ledger().sequence() + 30 * 17_280;
        let approve = MockAuthInvoke {
            contract: &s.token,
            fn_name: "approve",
            args: (&s.who, &s.plans, 300_i128, until).into_val(&env),
            sub_invokes: &[],
        };
        let whole = MockAuthInvoke {
            contract: &s.plans,
            fn_name: "join",
            args: (&s.who, 100_i128, 500_u32).into_val(&env),
            sub_invokes: std::slice::from_ref(&approve),
        };
        // What the payer signed when they were shown a payment every 500 ledgers.
        env.mock_auths(&[MockAuth {
            address: &s.who,
            invoke: if tied { &whole } else { &approve },
        }]);
        PlanLooseClient::new(&env, &s.plans)
            .try_join(&s.who, &100, &every)
            .is_ok()
    };
    assert!(submit(loose, false, 500) && submit(tied, true, 500));
    assert!(submit(loose, false, 0), "the submitter chose the schedule");
    assert!(!submit(tied, true, 0));
}
