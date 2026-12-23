#![no_std]
//! A swap whose sides can be submitted separately. DO NOT COPY: `swap` checks nobody.

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, token::TokenClient, Address, Env,
};

#[contracterror]
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    /// Both amounts must be greater than zero.
    InvalidAmount = 1,
    /// The two sides must be different people.
    SamePerson = 2,
}

/// One side of a swap: who gives how much of which token.
#[soroban_sdk::contracttype]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Side {
    pub who: Address,
    pub token: Address,
    pub amount: i128,
}

#[contractevent]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Swapped {
    #[topic]
    pub a: Address,
    #[topic]
    pub b: Address,
    pub gave_a: i128,
    pub gave_b: i128,
}

#[contract]
pub struct SwapLoose;

#[contractimpl]
impl SwapLoose {
    /// Give `a`'s tokens to `b` and `b`'s tokens to `a`. Both happen or neither does.
    ///
    /// The contract stores nothing, so there is no storage to keep alive.
    pub fn swap(env: Env, a: Side, b: Side) -> Result<(), Error> {
        if a.amount <= 0 || b.amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        if a.who == b.who {
            return Err(Error::SamePerson);
        }
        // Missing on purpose: `a.who.require_auth()` and `b.who.require_auth()`. Each person then
        // signs a bare transfer to the other, with nothing about what they get in return.
        TokenClient::new(&env, &a.token).transfer(&a.who, &b.who, &a.amount);
        TokenClient::new(&env, &b.token).transfer(&b.who, &a.who, &b.amount);
        Swapped {
            a: a.who,
            b: b.who,
            gave_a: a.amount,
            gave_b: b.amount,
        }
        .publish(&env);
        Ok(())
    }
}

#[cfg(test)]
mod test;
