use super::*;
use soroban_sdk::{
    testutils::{storage::Persistent as _, Address as _, Events as _},
    token::StellarAssetClient,
    Event as _,
};

struct Setup {
    env: Env,
    user: Address,
    token: Address,
    vault: Address,
}

fn setup() -> Setup {
    let env = Env::default();
    env.mock_all_auths_allowing_non_root_auth();
    let user = Address::generate(&env);
    let token = env
        .register_stellar_asset_contract_v2(Address::generate(&env))
        .address();
    StellarAssetClient::new(&env, &token).mint(&user, &1_000);
    let vault = env.register(VaultLoose, (token.clone(),));
    Setup {
        env,
        user,
        token,
        vault,
    }
}

#[test]
fn deposit_moves_tokens_and_credits_shares() {
    let s = setup();
    let vault = VaultLooseClient::new(&s.env, &s.vault);
    assert_eq!(vault.deposit(&s.user, &400), 400);
    assert_eq!(
        s.env.events().all().filter_by_contract(&s.vault),
        [Deposited {
            from: s.user.clone(),
            amount: 400
        }
        .to_xdr(&s.env, &s.vault)]
    );
    assert_eq!(vault.shares(&s.user), 400);
    assert_eq!(TokenClient::new(&s.env, &s.token).balance(&s.vault), 400);
}

#[test]
fn withdraw_burns_shares_and_returns_tokens() {
    let s = setup();
    let vault = VaultLooseClient::new(&s.env, &s.vault);
    vault.deposit(&s.user, &400);
    assert_eq!(vault.withdraw(&s.user, &150), 250);
    assert_eq!(TokenClient::new(&s.env, &s.token).balance(&s.user), 750);
}

#[test]
fn rejects_amounts_that_are_not_positive() {
    let s = setup();
    let vault = VaultLooseClient::new(&s.env, &s.vault);
    for amount in [0, -1] {
        assert_eq!(
            vault.try_deposit(&s.user, &amount),
            Err(Ok(Error::InvalidAmount))
        );
        assert_eq!(
            vault.try_withdraw(&s.user, &amount),
            Err(Ok(Error::InvalidAmount))
        );
    }
}

#[test]
fn rejects_withdrawing_more_than_deposited() {
    let s = setup();
    let vault = VaultLooseClient::new(&s.env, &s.vault);
    vault.deposit(&s.user, &10);
    assert_eq!(
        vault.try_withdraw(&s.user, &11),
        Err(Ok(Error::InsufficientShares))
    );
}

#[test]
fn rejects_a_share_balance_that_would_overflow() {
    let s = setup();
    s.env
        .as_contract(&s.vault, || write_shares(&s.env, &s.user, i128::MAX));
    let vault = VaultLooseClient::new(&s.env, &s.vault);
    assert_eq!(vault.try_deposit(&s.user, &1), Err(Ok(Error::Overflow)));
}

#[test]
fn reports_a_missing_token() {
    let s = setup();
    s.env.as_contract(&s.vault, || {
        s.env.storage().instance().remove(&DataKey::Token)
    });
    let vault = VaultLooseClient::new(&s.env, &s.vault);
    assert_eq!(
        vault.try_deposit(&s.user, &1),
        Err(Ok(Error::NotInitialized))
    );
}

#[test]
fn withdraw_needs_the_owner() {
    let s = setup();
    let vault = VaultLooseClient::new(&s.env, &s.vault);
    vault.deposit(&s.user, &10);
    s.env.set_auths(&[]);
    assert!(vault.try_withdraw(&s.user, &10).is_err());
    assert_eq!(vault.shares(&s.user), 10);
}

#[test]
fn deposit_extends_the_share_entry_to_thirty_days() {
    let s = setup();
    VaultLooseClient::new(&s.env, &s.vault).deposit(&s.user, &10);
    let ttl = s.env.as_contract(&s.vault, || {
        s.env
            .storage()
            .persistent()
            .get_ttl(&DataKey::Shares(s.user.clone()))
    });
    assert_eq!(ttl, EXTEND_TO);
}
