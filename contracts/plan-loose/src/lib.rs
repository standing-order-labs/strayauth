#![no_std]
//! A payment plan with a stray authorization. DO NOT COPY: `join` never checks the payer.

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, token::TokenClient,
    Address, Env,
};

/// About one day of ledgers at five seconds each.
const DAY: u32 = 17_280;
/// Entries are extended to 30 days once they have less than 29 days left.
const EXTEND_TO: u32 = 30 * DAY;
const THRESHOLD: u32 = 29 * DAY;
/// How long the allowance lasts.
const APPROVAL: u32 = 30 * DAY;
/// Payments covered by one allowance.
const PAYMENTS: i128 = 3;

#[contracterror]
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    /// The price must be greater than zero.
    InvalidPrice = 1,
    /// The price is too large to multiply.
    Overflow = 2,
    /// This address has a plan already.
    AlreadyJoined = 3,
    /// This address has no plan.
    NoPlan = 4,
    /// The next payment is not due yet.
    NotDue = 5,
    /// Every payment of this plan was collected.
    Finished = 6,
    /// The contract has no terms configured.
    NotInitialized = 7,
}

#[contracttype]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Terms {
    pub token: Address,
    pub merchant: Address,
}

#[contracttype]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub price: i128,
    /// Ledgers between two payments.
    pub every: u32,
    /// The first ledger in which the next payment may be collected.
    pub next: u32,
    pub left: u32,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    /// Token and merchant. Instance storage: read on every call and never grows.
    Terms,
    /// One plan. Persistent storage: a lost entry would let someone join, and be charged, twice.
    Plan(Address),
}

#[contractevent]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Joined {
    #[topic]
    pub who: Address,
    pub price: i128,
    pub every: u32,
}

#[contractevent]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Collected {
    #[topic]
    pub who: Address,
    pub price: i128,
    pub left: u32,
}

#[contract]
pub struct PlanLoose;

#[contractimpl]
impl PlanLoose {
    pub fn __constructor(env: Env, token: Address, merchant: Address) {
        env.storage()
            .instance()
            .set(&DataKey::Terms, &Terms { token, merchant });
    }

    /// Agree to three payments of `price`, at least `every` ledgers apart.
    pub fn join(env: Env, who: Address, price: i128, every: u32) -> Result<(), Error> {
        // Missing on purpose: `who.require_auth()`. The payer's authorization then starts at the
        // token's `approve`, which says nothing about a plan or how often it is charged.
        if price <= 0 {
            return Err(Error::InvalidPrice);
        }
        let total = price.checked_mul(PAYMENTS).ok_or(Error::Overflow)?;
        if read_plan(&env, &who).is_some() {
            return Err(Error::AlreadyJoined);
        }
        let now = env.ledger().sequence();
        let until = now.checked_add(APPROVAL).ok_or(Error::Overflow)?;
        let spender = env.current_contract_address();
        TokenClient::new(&env, &read_terms(&env)?.token).approve(&who, &spender, &total, &until);
        write_plan(
            &env,
            &who,
            &Plan {
                price,
                every,
                next: now,
                left: PAYMENTS as u32,
            },
        );
        Joined { who, price, every }.publish(&env);
        Ok(())
    }

    /// Move one payment to the merchant. Anyone may call this once the payment is due.
    pub fn collect(env: Env, who: Address) -> Result<(), Error> {
        let terms = read_terms(&env)?;
        let mut plan = read_plan(&env, &who).ok_or(Error::NoPlan)?;
        if plan.left == 0 {
            return Err(Error::Finished);
        }
        let now = env.ledger().sequence();
        if now < plan.next {
            return Err(Error::NotDue);
        }
        plan.left -= 1;
        plan.next = now.checked_add(plan.every).ok_or(Error::Overflow)?;
        write_plan(&env, &who, &plan);
        let spender = env.current_contract_address();
        TokenClient::new(&env, &terms.token).transfer_from(
            &spender,
            &who,
            &terms.merchant,
            &plan.price,
        );
        Collected {
            who,
            price: plan.price,
            left: plan.left,
        }
        .publish(&env);
        Ok(())
    }

    /// The plan of `who`, if there is one.
    pub fn plan(env: Env, who: Address) -> Option<Plan> {
        read_plan(&env, &who)
    }
}

fn read_terms(env: &Env) -> Result<Terms, Error> {
    env.storage().instance().extend_ttl(THRESHOLD, EXTEND_TO);
    env.storage()
        .instance()
        .get(&DataKey::Terms)
        .ok_or(Error::NotInitialized)
}

fn read_plan(env: &Env, who: &Address) -> Option<Plan> {
    env.storage().persistent().get(&DataKey::Plan(who.clone()))
}

fn write_plan(env: &Env, who: &Address, plan: &Plan) {
    let key = DataKey::Plan(who.clone());
    env.storage().persistent().set(&key, plan);
    env.storage()
        .persistent()
        .extend_ttl(&key, THRESHOLD, EXTEND_TO);
}

#[cfg(test)]
mod test;
