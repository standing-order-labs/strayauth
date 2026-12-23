#![no_std]
//! Rewards that each address can claim once. A claim is complete on its own.

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, Address, Env,
};

/// About one day of ledgers at five seconds each.
const DAY: u32 = 17_280;
/// Entries are extended to 30 days once they have less than 29 days left.
const EXTEND_TO: u32 = 30 * DAY;
const THRESHOLD: u32 = 29 * DAY;

/// Points given for a claim.
pub const REWARD: i128 = 10;

#[contracterror]
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    /// This address already claimed.
    AlreadyClaimed = 1,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    /// Points of one address. Persistent storage: a lost entry would allow a second claim.
    Points(Address),
}

#[contractevent]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Claimed {
    #[topic]
    pub who: Address,
    pub points: i128,
}

#[contract]
pub struct Rewards;

#[contractimpl]
impl Rewards {
    /// Give `who` the reward, once.
    pub fn claim(env: Env, who: Address) -> Result<(), Error> {
        who.require_auth();
        let key = DataKey::Points(who.clone());
        if env.storage().persistent().has(&key) {
            return Err(Error::AlreadyClaimed);
        }
        env.storage().persistent().set(&key, &REWARD);
        env.storage()
            .persistent()
            .extend_ttl(&key, THRESHOLD, EXTEND_TO);
        Claimed {
            who,
            points: REWARD,
        }
        .publish(&env);
        Ok(())
    }

    /// Points held by `who`.
    pub fn points(env: Env, who: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::Points(who))
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod test;
