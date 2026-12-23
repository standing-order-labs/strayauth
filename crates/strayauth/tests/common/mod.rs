//! Scenarios shared by the integration tests.
#![allow(dead_code)] // Each test file uses a different part of this module.

use soroban_sdk::{
    testutils::Address as _,
    token::{StellarAssetClient, TokenClient},
    Address, Env, IntoVal,
};
use strayauth::{Call, Probe};

pub const START: i128 = 1_000;

pub struct Vault {
    pub user: Address,
    pub token: Address,
    pub vault: Address,
}

pub fn vault(env: &Env, register: fn(&Env, &Address) -> Address) -> Vault {
    let user = Address::generate(env);
    let token = env
        .register_stellar_asset_contract_v2(Address::generate(env))
        .address();
    StellarAssetClient::new(env, &token).mint(&user, &START);
    let vault = register(env, &token);
    Vault { user, token, vault }
}

pub fn deposit<'a>(register: fn(&Env, &Address) -> Address, amount: i128) -> Probe<'a, Vault> {
    Probe::new(
        move |env| vault(env, register),
        move |env, s| Call::new(env, &s.vault, "deposit", (&s.user, amount).into_val(env)).unwrap(),
    )
}

pub fn loose(env: &Env, token: &Address) -> Address {
    env.register(vault_loose::VaultLoose, (token.clone(),))
}

pub fn tied(env: &Env, token: &Address) -> Address {
    env.register(vault_tied::VaultTied, (token.clone(),))
}

pub fn balance(env: &Env, token: &Address, who: &Address) -> i128 {
    TokenClient::new(env, token).balance(who)
}

/// Tokens in the vault equal the shares it issued. Both vaults have the same `shares` function.
pub fn backed(env: &Env, s: &Vault) -> bool {
    let shares = vault_loose::VaultLooseClient::new(env, &s.vault).shares(&s.user);
    balance(env, &s.token, &s.vault) == shares
}
