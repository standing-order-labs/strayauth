//! Scenarios that start from saved ledger state.

mod common;

use soroban_sdk::{testutils::Address as _, token::StellarAssetClient, Address, Env, IntoVal};
use strayauth::{Call, LedgerSnapshot, Probe};

/// A ledger that already holds a token and a user with 1,000 of it.
fn saved() -> (LedgerSnapshot, String, String) {
    let env = Env::default();
    env.mock_all_auths();
    let user = Address::generate(&env);
    let token = env
        .register_stellar_asset_contract_v2(Address::generate(&env))
        .address();
    StellarAssetClient::new(&env, &token).mint(&user, &1_000);
    let ids = (user.to_string().to_string(), token.to_string().to_string());
    (env.to_ledger_snapshot(), ids.0, ids.1)
}

#[test]
fn replays_start_from_the_saved_balances() {
    let (snapshot, user, token) = saved();
    let sequence = snapshot.sequence_number;
    let report = Probe::new(
        |env| {
            assert_eq!(env.ledger().sequence(), sequence);
            let token = Address::from_str(env, &token);
            // Generated addresses would repeat those in the snapshot, so place the vault by hand.
            let vault = Address::from_str(
                env,
                "CAAQCAIBAEAQCAIBAEAQCAIBAEAQCAIBAEAQCAIBAEAQCAIBAEAQC526",
            );
            env.register_at(&vault, vault_loose::VaultLoose, (token.clone(),));
            common::Vault {
                user: Address::from_str(env, &user),
                token,
                vault,
            }
        },
        |env, s| Call::new(env, &s.vault, "deposit", (&s.user, 100_i128).into_val(env)).unwrap(),
    )
    .on_ledger(snapshot)
    .watch("user tokens", |env, s| {
        common::balance(env, &s.token, &s.user)
    })
    .invariant("backed", common::backed)
    .run()
    .unwrap();
    assert_eq!(report.broken().count(), 1);
    let tokens = &report.findings[0].watched[0];
    assert_eq!((tokens.before, tokens.detached), (1_000, 900));
}
