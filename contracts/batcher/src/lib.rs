#![no_std]
//! Claims rewards for several addresses in one call.
//!
//! `claim_many` does not check the claimers, so each of them signs an entry that starts at
//! `claim`. Every such entry can be submitted alone. That is harmless here, because a claim does
//! the same thing inside a batch and outside it.

use soroban_sdk::{contract, contractclient, contracterror, contractimpl, Address, Env, Vec};

/// Most addresses one batch may hold, so a batch stays inside the network's resource limits.
pub const MAX_BATCH: u32 = 10;

#[contracterror]
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    /// A batch must hold between one and `MAX_BATCH` addresses.
    BatchSize = 1,
}

/// The part of the rewards contract this one calls.
#[contractclient(name = "ClaimClient")]
pub trait Claim {
    fn claim(env: Env, who: Address);
}

#[contract]
pub struct Batcher;

#[contractimpl]
impl Batcher {
    /// Claim for several addresses at once. All succeed or none do.
    pub fn claim_many(env: Env, rewards: Address, claimers: Vec<Address>) -> Result<(), Error> {
        if claimers.is_empty() || claimers.len() > MAX_BATCH {
            return Err(Error::BatchSize);
        }
        let client = ClaimClient::new(&env, &rewards);
        for who in claimers.iter() {
            client.claim(&who);
        }
        Ok(())
    }
}

#[cfg(test)]
mod test;
