use super::*;
use soroban_sdk::{
    testutils::{Address as _, Events as _},
    token::StellarAssetClient,
    Event as _,
};

fn side(env: &Env, amount: i128) -> Side {
    let who = Address::generate(env);
    let token = env
        .register_stellar_asset_contract_v2(Address::generate(env))
        .address();
    StellarAssetClient::new(env, &token).mint(&who, &1_000);
    Side { who, token, amount }
}

fn setup() -> (Env, Address, Side, Side) {
    let env = Env::default();
    env.mock_all_auths_allowing_non_root_auth();
    let (a, b) = (side(&env, 100), side(&env, 7));
    let swap = env.register(SwapLoose, ());
    (env, swap, a, b)
}

#[test]
fn both_sides_receive_what_the_other_gave() {
    let (env, swap, a, b) = setup();
    SwapLooseClient::new(&env, &swap).swap(&a, &b);
    let event = Swapped {
        a: a.who.clone(),
        b: b.who.clone(),
        gave_a: 100,
        gave_b: 7,
    };
    assert_eq!(
        env.events().all().filter_by_contract(&swap),
        [event.to_xdr(&env, &swap)]
    );
    assert_eq!(TokenClient::new(&env, &a.token).balance(&b.who), 100);
    assert_eq!(TokenClient::new(&env, &b.token).balance(&a.who), 7);
}

#[test]
fn a_side_that_cannot_pay_undoes_the_other() {
    let (env, swap, a, mut b) = setup();
    b.amount = 1_001;
    assert!(SwapLooseClient::new(&env, &swap).try_swap(&a, &b).is_err());
    assert_eq!(TokenClient::new(&env, &a.token).balance(&a.who), 1_000);
}

#[test]
fn rejects_amounts_that_are_not_positive() {
    let (env, swap, a, b) = setup();
    let client = SwapLooseClient::new(&env, &swap);
    for amount in [0, -1] {
        let bad = Side {
            amount,
            ..a.clone()
        };
        assert_eq!(client.try_swap(&bad, &b), Err(Ok(Error::InvalidAmount)));
        assert_eq!(client.try_swap(&b, &bad), Err(Ok(Error::InvalidAmount)));
    }
}

#[test]
fn rejects_a_swap_with_oneself() {
    let (env, swap, a, b) = setup();
    let same = Side {
        who: a.who.clone(),
        ..b
    };
    assert_eq!(
        SwapLooseClient::new(&env, &swap).try_swap(&a, &same),
        Err(Ok(Error::SamePerson))
    );
}

#[test]
fn needs_both_people() {
    let (env, swap, a, b) = setup();
    env.set_auths(&[]);
    assert!(SwapLooseClient::new(&env, &swap).try_swap(&a, &b).is_err());
}
