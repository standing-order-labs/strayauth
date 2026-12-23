use super::*;
use soroban_sdk::{
    testutils::{storage::Persistent as _, Address as _, Events as _, Ledger as _},
    token::StellarAssetClient,
    Event as _,
};

struct Setup {
    env: Env,
    who: Address,
    merchant: Address,
    token: Address,
    id: Address,
}

fn setup() -> Setup {
    let env = Env::default();
    env.mock_all_auths_allowing_non_root_auth();
    let (who, merchant) = (Address::generate(&env), Address::generate(&env));
    let token = env
        .register_stellar_asset_contract_v2(Address::generate(&env))
        .address();
    StellarAssetClient::new(&env, &token).mint(&who, &1_000);
    let id = env.register(PlanLoose, (token.clone(), merchant.clone()));
    Setup {
        env,
        who,
        merchant,
        token,
        id,
    }
}

#[test]
fn joining_approves_three_payments_and_writes_the_plan() {
    let s = setup();
    let plans = PlanLooseClient::new(&s.env, &s.id);
    plans.join(&s.who, &100, &10);
    assert_eq!(
        s.env.events().all().filter_by_contract(&s.id),
        [Joined {
            who: s.who.clone(),
            price: 100,
            every: 10
        }
        .to_xdr(&s.env, &s.id)]
    );
    assert_eq!(
        TokenClient::new(&s.env, &s.token).allowance(&s.who, &s.id),
        300
    );
    assert_eq!(plans.plan(&s.who).unwrap().left, 3);
}

#[test]
fn collects_three_payments_and_no_more() {
    let s = setup();
    let plans = PlanLooseClient::new(&s.env, &s.id);
    plans.join(&s.who, &100, &10);
    for left in [2, 1, 0] {
        plans.collect(&s.who);
        assert_eq!(
            s.env.events().all().filter_by_contract(&s.id),
            [Collected {
                who: s.who.clone(),
                price: 100,
                left
            }
            .to_xdr(&s.env, &s.id)]
        );
        s.env
            .ledger()
            .with_mut(|ledger| ledger.sequence_number += 10);
    }
    assert_eq!(TokenClient::new(&s.env, &s.token).balance(&s.merchant), 300);
    assert_eq!(plans.try_collect(&s.who), Err(Ok(Error::Finished)));
}

#[test]
fn does_not_collect_early() {
    let s = setup();
    let plans = PlanLooseClient::new(&s.env, &s.id);
    plans.join(&s.who, &100, &10);
    plans.collect(&s.who);
    s.env
        .ledger()
        .with_mut(|ledger| ledger.sequence_number += 9);
    assert_eq!(plans.try_collect(&s.who), Err(Ok(Error::NotDue)));
}

#[test]
fn collects_nothing_without_a_plan() {
    let s = setup();
    let plans = PlanLooseClient::new(&s.env, &s.id);
    assert_eq!(plans.try_collect(&s.who), Err(Ok(Error::NoPlan)));
}

#[test]
fn an_address_joins_only_once() {
    let s = setup();
    let plans = PlanLooseClient::new(&s.env, &s.id);
    plans.join(&s.who, &100, &10);
    assert_eq!(
        plans.try_join(&s.who, &5, &10),
        Err(Ok(Error::AlreadyJoined))
    );
}

#[test]
fn rejects_prices_that_cannot_work() {
    let s = setup();
    let plans = PlanLooseClient::new(&s.env, &s.id);
    for price in [0, -1] {
        assert_eq!(
            plans.try_join(&s.who, &price, &1),
            Err(Ok(Error::InvalidPrice))
        );
    }
    assert_eq!(
        plans.try_join(&s.who, &i128::MAX, &1),
        Err(Ok(Error::Overflow))
    );
}

#[test]
fn reports_missing_terms() {
    let s = setup();
    s.env
        .as_contract(&s.id, || s.env.storage().instance().remove(&DataKey::Terms));
    let plans = PlanLooseClient::new(&s.env, &s.id);
    assert_eq!(
        plans.try_join(&s.who, &1, &1),
        Err(Ok(Error::NotInitialized))
    );
}

#[test]
fn joining_needs_the_payer() {
    let s = setup();
    s.env.set_auths(&[]);
    let plans = PlanLooseClient::new(&s.env, &s.id);
    assert!(plans.try_join(&s.who, &100, &10).is_err());
}

#[test]
fn the_plan_entry_lives_thirty_days_from_the_last_write() {
    let s = setup();
    PlanLooseClient::new(&s.env, &s.id).join(&s.who, &100, &10);
    let ttl = s.env.as_contract(&s.id, || {
        s.env
            .storage()
            .persistent()
            .get_ttl(&DataKey::Plan(s.who.clone()))
    });
    assert_eq!(ttl, EXTEND_TO);
}
