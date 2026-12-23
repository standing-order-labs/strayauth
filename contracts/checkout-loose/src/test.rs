use super::*;
use soroban_sdk::{
    testutils::{storage::Persistent as _, Address as _, Events as _},
    token::StellarAssetClient,
    Event as _,
};

struct Setup {
    env: Env,
    buyer: Address,
    merchant: Address,
    token: Address,
    shop: Address,
}

fn setup() -> Setup {
    let env = Env::default();
    env.mock_all_auths_allowing_non_root_auth();
    let (buyer, merchant) = (Address::generate(&env), Address::generate(&env));
    let token = env
        .register_stellar_asset_contract_v2(Address::generate(&env))
        .address();
    StellarAssetClient::new(&env, &token).mint(&buyer, &1_000);
    let shop = env.register(CheckoutLoose, (token.clone(), merchant.clone()));
    Setup {
        env,
        buyer,
        merchant,
        token,
        shop,
    }
}

#[test]
fn paying_an_order_moves_the_price_and_marks_it_paid() {
    let s = setup();
    let shop = CheckoutLooseClient::new(&s.env, &s.shop);
    shop.open(&1, &250);
    assert!(!shop.is_paid(&1));
    shop.pay(&s.buyer, &1);
    assert_eq!(
        s.env.events().all().filter_by_contract(&s.shop),
        [Paid {
            order: 1,
            buyer: s.buyer.clone(),
            price: 250
        }
        .to_xdr(&s.env, &s.shop)]
    );
    assert!(shop.is_paid(&1));
    assert_eq!(TokenClient::new(&s.env, &s.token).balance(&s.merchant), 250);
}

#[test]
fn an_order_is_paid_only_once() {
    let s = setup();
    let shop = CheckoutLooseClient::new(&s.env, &s.shop);
    shop.open(&1, &250);
    shop.pay(&s.buyer, &1);
    assert_eq!(shop.try_pay(&s.buyer, &1), Err(Ok(Error::AlreadyPaid)));
}

#[test]
fn an_order_is_opened_only_once_and_announced() {
    let s = setup();
    let shop = CheckoutLooseClient::new(&s.env, &s.shop);
    shop.open(&1, &250);
    assert_eq!(
        s.env.events().all().filter_by_contract(&s.shop),
        [Opened {
            order: 1,
            price: 250
        }
        .to_xdr(&s.env, &s.shop)]
    );
    assert_eq!(shop.try_open(&1, &300), Err(Ok(Error::AlreadyOpen)));
}

#[test]
fn rejects_prices_that_are_not_positive() {
    let s = setup();
    let shop = CheckoutLooseClient::new(&s.env, &s.shop);
    for price in [0, -1] {
        assert_eq!(shop.try_open(&1, &price), Err(Ok(Error::InvalidPrice)));
    }
}

#[test]
fn rejects_an_unknown_order() {
    let s = setup();
    let shop = CheckoutLooseClient::new(&s.env, &s.shop);
    assert_eq!(shop.try_pay(&s.buyer, &9), Err(Ok(Error::UnknownOrder)));
    assert!(!shop.is_paid(&9));
}

#[test]
fn reports_a_missing_shop() {
    let s = setup();
    s.env.as_contract(&s.shop, || {
        s.env.storage().instance().remove(&DataKey::Shop)
    });
    let shop = CheckoutLooseClient::new(&s.env, &s.shop);
    assert_eq!(shop.try_pay(&s.buyer, &1), Err(Ok(Error::NotInitialized)));
}

#[test]
fn only_the_merchant_opens_orders() {
    let s = setup();
    s.env.set_auths(&[]);
    let shop = CheckoutLooseClient::new(&s.env, &s.shop);
    assert!(shop.try_open(&1, &250).is_err());
}

#[test]
fn paying_extends_the_order_entry_to_thirty_days() {
    let s = setup();
    let shop = CheckoutLooseClient::new(&s.env, &s.shop);
    shop.open(&1, &250);
    shop.pay(&s.buyer, &1);
    let ttl = s.env.as_contract(&s.shop, || {
        s.env.storage().persistent().get_ttl(&DataKey::Order(1))
    });
    assert_eq!(ttl, EXTEND_TO);
}
