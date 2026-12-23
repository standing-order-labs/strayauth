//! Whoever holds a stray entry also chooses when to submit it.

use soroban_sdk::{
    contract, contractclient, contractimpl, testutils::Address as _, Address, Env, IntoVal,
};
use strayauth::{Call, Probe, Verdict};

/// Sells at a price that rises by one every ledger, until ledger 50.
#[contract]
struct Sale;

#[contractimpl]
impl Sale {
    pub fn buy(env: Env, user: Address) {
        user.require_auth();
        assert!(env.ledger().sequence() < 50, "sale over");
        env.storage()
            .instance()
            .set(&0_u32, &env.ledger().sequence());
    }

    pub fn paid(env: Env) -> u32 {
        env.storage().instance().get(&0_u32).unwrap_or(0)
    }

    pub fn time(env: Env) -> u64 {
        env.ledger().timestamp()
    }
}

#[contractclient(name = "BuyClient")]
#[allow(dead_code)] // Only the generated client is used.
trait Buy {
    fn buy(env: Env, user: Address);
}

/// Forwards to the sale without checking the user.
#[contract]
struct Broker;

#[contractimpl]
impl Broker {
    pub fn buy(env: Env, sale: Address, user: Address) {
        BuyClient::new(&env, &sale).buy(&user);
    }
}

fn purchase<'a>() -> Probe<'a, Address> {
    Probe::new(
        |env| env.register(Sale, ()),
        |env, sale| {
            let broker = env.register(Broker, ());
            Call::new(
                env,
                &broker,
                "buy",
                (sale, Address::generate(env)).into_val(env),
            )
            .unwrap()
        },
    )
    .watch("paid", |env, sale| {
        i128::from(SaleClient::new(env, sale).paid())
    })
    .watch("time", |env, sale| {
        i128::from(SaleClient::new(env, sale).time())
    })
}

#[test]
fn a_later_replay_sees_the_later_ledger() {
    let report = purchase().later(20).run().unwrap();
    assert_eq!(report.findings[0].verdict, Verdict::Detached);
    let [paid, time] = &report.findings[0].watched[..] else {
        panic!("two numbers expected")
    };
    assert_eq!(paid.detached - paid.intended, 20);
    assert_eq!(time.detached - time.intended, 100);
}

#[test]
fn a_replay_after_the_deadline_is_refused() {
    let report = purchase().later(60).run().unwrap();
    assert!(matches!(report.findings[0].verdict, Verdict::Refused(_)));
}

#[test]
fn without_a_delay_the_replay_happens_at_once() {
    let report = purchase().run().unwrap();
    let paid = &report.findings[0].watched[0];
    assert_eq!(paid.detached, paid.intended);
}
