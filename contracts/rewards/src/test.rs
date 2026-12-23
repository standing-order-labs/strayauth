use super::*;
use soroban_sdk::{
    testutils::{storage::Persistent as _, Address as _, Events as _},
    Event as _,
};

fn setup() -> (Env, Address, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let contract = env.register(Rewards, ());
    let who = Address::generate(&env);
    (env, contract, who)
}

#[test]
fn a_claim_gives_points_and_an_event() {
    let (env, contract, who) = setup();
    let client = RewardsClient::new(&env, &contract);
    assert_eq!(client.points(&who), 0);
    client.claim(&who);
    assert_eq!(
        env.events().all().filter_by_contract(&contract),
        [Claimed {
            who: who.clone(),
            points: REWARD
        }
        .to_xdr(&env, &contract)]
    );
    assert_eq!(client.points(&who), REWARD);
}

#[test]
fn a_second_claim_is_rejected() {
    let (env, contract, who) = setup();
    let client = RewardsClient::new(&env, &contract);
    client.claim(&who);
    assert_eq!(client.try_claim(&who), Err(Ok(Error::AlreadyClaimed)));
}

#[test]
fn a_claim_needs_the_claimer() {
    let (env, contract, who) = setup();
    env.set_auths(&[]);
    let client = RewardsClient::new(&env, &contract);
    assert!(client.try_claim(&who).is_err());
    assert_eq!(client.points(&who), 0);
}

#[test]
fn a_claim_keeps_its_entry_for_thirty_days() {
    let (env, contract, who) = setup();
    RewardsClient::new(&env, &contract).claim(&who);
    let ttl = env.as_contract(&contract, || {
        env.storage()
            .persistent()
            .get_ttl(&DataKey::Points(who.clone()))
    });
    assert_eq!(ttl, EXTEND_TO);
}
