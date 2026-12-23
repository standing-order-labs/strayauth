//! A call that only works with mocked authorization must be reported, not replayed.

mod common;

use soroban_sdk::{
    contract, contractimpl, testutils::Address as _, token::StellarAssetClient, Address, Env,
    IntoVal,
};
use strayauth::{Call, Probe, ProbeError, Unsupported};
use vault_tied::{VaultTied, VaultTiedClient};

/// A treasury that deposits its own tokens but forgets `authorize_as_current_contract`.
#[contract]
struct ForgetfulTreasury;

#[contractimpl]
impl ForgetfulTreasury {
    pub fn invest(env: Env, vault: Address, amount: i128) {
        VaultTiedClient::new(&env, &vault).deposit(&env.current_contract_address(), &amount);
    }
}

#[test]
fn a_treasury_that_forgets_to_authorize_its_transfer_is_refused() {
    let probe = Probe::new(
        |env| {
            let token = env
                .register_stellar_asset_contract_v2(Address::generate(env))
                .address();
            let treasury = env.register(ForgetfulTreasury, ());
            StellarAssetClient::new(env, &token).mint(&treasury, &100);
            (treasury, env.register(VaultTied, (token,)))
        },
        |env, (treasury, vault)| {
            Call::new(env, treasury, "invest", (vault, 100_i128).into_val(env)).unwrap()
        },
    );
    match probe.record() {
        Err(ProbeError::Unsupported(_, Unsupported::DeployedContract)) => {}
        other => panic!("expected an unsupported contract authorizer, got {other:?}"),
    }
}

#[test]
fn an_ordinary_deposit_is_confirmed_with_signatures() {
    assert!(common::deposit(common::loose, 100).record().is_ok());
    assert!(common::deposit(common::tied, 100).record().is_ok());
}
