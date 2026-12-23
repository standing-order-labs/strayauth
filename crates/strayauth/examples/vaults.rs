//! Probe two vaults that differ by one line. Run with `cargo run --example vaults`.

use soroban_sdk::{
    testutils::Address as _,
    token::{StellarAssetClient, TokenClient},
    Address, Env, IntoVal,
};
use strayauth::{Call, Probe, Report};
use vault_loose::{VaultLoose, VaultLooseClient};
use vault_tied::VaultTied;

struct Scenario {
    user: Address,
    token: Address,
    vault: Address,
}

/// A user with 1,000 tokens deposits 100 of them.
fn deposit(register: fn(&Env, &Address) -> Address) -> Report {
    Probe::new(
        move |env| {
            let user = Address::generate(env);
            let token = env
                .register_stellar_asset_contract_v2(Address::generate(env))
                .address();
            StellarAssetClient::new(env, &token).mint(&user, &1_000);
            let vault = register(env, &token);
            Scenario { user, token, vault }
        },
        |env, s| {
            Call::new(env, &s.vault, "deposit", (&s.user, 100_i128).into_val(env))
                .expect("the arguments are plain values")
        },
    )
    .watch("user tokens", |env, s| {
        TokenClient::new(env, &s.token).balance(&s.user)
    })
    // Both vaults have the same interface, so one client reads both.
    .watch("user shares", |env, s| {
        VaultLooseClient::new(env, &s.vault).shares(&s.user)
    })
    .invariant("tokens held equal shares issued", |env, s| {
        TokenClient::new(env, &s.token).balance(&s.vault)
            == VaultLooseClient::new(env, &s.vault).shares(&s.user)
    })
    .run()
    .expect("the deposit works")
}

fn main() {
    println!("vault-tied: deposit calls from.require_auth()");
    println!(
        "{}",
        deposit(|env, token| env.register(VaultTied, (token.clone(),)))
    );
    println!("vault-loose: deposit does not");
    print!(
        "{}",
        deposit(|env, token| env.register(VaultLoose, (token.clone(),)))
    );
}
