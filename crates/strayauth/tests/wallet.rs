//! Smart wallets: contracts that approve calls with their own `__check_auth`.

mod common;

use soroban_sdk::{
    auth::{Context, CustomAccountInterface},
    contract, contracterror, contractimpl,
    crypto::Hash,
    testutils::Address as _,
    token::StellarAssetClient,
    Address, Env, IntoVal, Vec,
};
use strayauth::{Call, Probe, ProbeError, Unsupported, Verdict};
use vault_loose::VaultLoose;
use vault_tied::VaultTied;

#[contracterror]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
enum WalletError {
    WrongPassword = 1,
}

/// Approves whatever comes with the right number. Real wallets check signatures.
#[contract]
struct Wallet;

#[contractimpl]
impl CustomAccountInterface for Wallet {
    type Signature = u32;
    type Error = WalletError;

    fn __check_auth(
        _env: Env,
        _payload: Hash<32>,
        password: u32,
        _contexts: Vec<Context>,
    ) -> Result<(), WalletError> {
        if password == 7 {
            Ok(())
        } else {
            Err(WalletError::WrongPassword)
        }
    }
}

fn deposit<'a>(register: fn(&Env, &Address) -> Address) -> Probe<'a, common::Vault> {
    Probe::new(
        move |env| {
            let user = env.register(Wallet, ());
            let token = env
                .register_stellar_asset_contract_v2(Address::generate(env))
                .address();
            StellarAssetClient::new(env, &token).mint(&user, &common::START);
            let vault = register(env, &token);
            common::Vault { user, token, vault }
        },
        |env, s| Call::new(env, &s.vault, "deposit", (&s.user, 100_i128).into_val(env)).unwrap(),
    )
}

fn loose(env: &Env, token: &Address) -> Address {
    env.register(VaultLoose, (token.clone(),))
}

fn tied(env: &Env, token: &Address) -> Address {
    env.register(VaultTied, (token.clone(),))
}

#[test]
fn a_deployed_wallet_is_an_error_until_its_signature_is_assumed() {
    let error = deposit(loose).run().unwrap_err();
    assert!(
        matches!(
            error,
            ProbeError::Unsupported(_, Unsupported::DeployedContract)
        ),
        "{error:?}"
    );
}

#[test]
fn an_assumed_wallet_leaves_the_same_stray_transfer() {
    let report = deposit(loose)
        .assume_signed_by(|s| s.user.clone())
        .invariant("backed", common::backed)
        .run()
        .unwrap();
    assert_eq!(
        report.findings[0].verdict,
        Verdict::Broken(vec!["backed".to_string()])
    );
    assert_eq!(report.findings[0].call_still_works, Some(false));
    let written = &report.findings[0].differences;
    assert_eq!(
        written.len(),
        1,
        "replacing the wallet is not a difference: {written:?}"
    );
}

#[test]
fn an_assumed_wallet_with_a_tied_deposit_is_clean() {
    deposit(tied)
        .assume_signed_by(|s| s.user.clone())
        .run()
        .unwrap()
        .assert_no_stray_auth();
}
