use super::*;
use rewards::{Rewards, RewardsClient, REWARD};
use soroban_sdk::{testutils::Address as _, vec};

fn setup() -> (Env, Address, Address) {
    let env = Env::default();
    env.mock_all_auths_allowing_non_root_auth();
    let batcher = env.register(Batcher, ());
    let rewards = env.register(Rewards, ());
    (env, batcher, rewards)
}

#[test]
fn a_batch_claims_for_everyone() {
    let (env, batcher, rewards) = setup();
    let (a, b) = (Address::generate(&env), Address::generate(&env));
    BatcherClient::new(&env, &batcher).claim_many(&rewards, &vec![&env, a.clone(), b.clone()]);
    let client = RewardsClient::new(&env, &rewards);
    assert_eq!((client.points(&a), client.points(&b)), (REWARD, REWARD));
}

#[test]
fn a_batch_with_one_bad_claim_changes_nothing() {
    let (env, batcher, rewards) = setup();
    let a = Address::generate(&env);
    let client = BatcherClient::new(&env, &batcher);
    assert!(client
        .try_claim_many(&rewards, &vec![&env, a.clone(), a.clone()])
        .is_err());
    assert_eq!(RewardsClient::new(&env, &rewards).points(&a), 0);
}

#[test]
fn rejects_empty_and_oversized_batches() {
    let (env, batcher, rewards) = setup();
    let client = BatcherClient::new(&env, &batcher);
    let mut many = Vec::new(&env);
    assert_eq!(
        client.try_claim_many(&rewards, &many),
        Err(Ok(Error::BatchSize))
    );
    for _ in 0..=MAX_BATCH {
        many.push_back(Address::generate(&env));
    }
    assert_eq!(
        client.try_claim_many(&rewards, &many),
        Err(Ok(Error::BatchSize))
    );
}

#[test]
fn a_batch_needs_every_claimer() {
    let (env, batcher, rewards) = setup();
    env.set_auths(&[]);
    let a = Address::generate(&env);
    let client = BatcherClient::new(&env, &batcher);
    assert!(client.try_claim_many(&rewards, &vec![&env, a]).is_err());
}
