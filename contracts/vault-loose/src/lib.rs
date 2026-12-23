#![no_std]
//! A deposit vault with a stray authorization. DO NOT COPY: `deposit` never checks the user.

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, token::TokenClient,
    Address, Env,
};

/// About one day of ledgers at five seconds each.
const DAY: u32 = 17_280;
/// Entries are extended to 30 days once they have less than 29 days left.
const EXTEND_TO: u32 = 30 * DAY;
const THRESHOLD: u32 = 29 * DAY;

#[contracterror]
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    /// Amounts must be greater than zero.
    InvalidAmount = 1,
    /// The account holds fewer shares than it asked to withdraw.
    InsufficientShares = 2,
    /// The share balance would not fit in an `i128`.
    Overflow = 3,
    /// The contract has no token configured.
    NotInitialized = 4,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    /// The deposit token. Instance storage: read on every call and never grows.
    Token,
    /// Shares held by one address. Persistent storage: losing it would lose a user's claim.
    Shares(Address),
}

#[contractevent]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Deposited {
    #[topic]
    pub from: Address,
    pub amount: i128,
}

#[contractevent]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Withdrawn {
    #[topic]
    pub from: Address,
    pub amount: i128,
}

#[contract]
pub struct VaultLoose;

#[contractimpl]
impl VaultLoose {
    pub fn __constructor(env: Env, token: Address) {
        env.storage().instance().set(&DataKey::Token, &token);
    }

    /// Move `amount` of the token from `from` into the vault and credit the same number of shares.
    pub fn deposit(env: Env, from: Address, amount: i128) -> Result<i128, Error> {
        // Missing on purpose: `from.require_auth()`. The token still checks the user, so this works,
        // but the user's authorization then starts at `transfer`, not here.
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        let shares = read_shares(&env, &from)
            .checked_add(amount)
            .ok_or(Error::Overflow)?;
        let token = read_token(&env)?;
        TokenClient::new(&env, &token).transfer(&from, env.current_contract_address(), &amount);
        write_shares(&env, &from, shares);
        Deposited { from, amount }.publish(&env);
        Ok(shares)
    }

    /// Burn `amount` shares and pay the same amount of the token back to `from`.
    pub fn withdraw(env: Env, from: Address, amount: i128) -> Result<i128, Error> {
        from.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        let shares = read_shares(&env, &from);
        if shares < amount {
            return Err(Error::InsufficientShares);
        }
        let left = shares - amount;
        write_shares(&env, &from, left);
        let token = read_token(&env)?;
        TokenClient::new(&env, &token).transfer(&env.current_contract_address(), &from, &amount);
        Withdrawn { from, amount }.publish(&env);
        Ok(left)
    }

    /// Shares held by `who`.
    pub fn shares(env: Env, who: Address) -> i128 {
        read_shares(&env, &who)
    }
}

fn read_token(env: &Env) -> Result<Address, Error> {
    env.storage().instance().extend_ttl(THRESHOLD, EXTEND_TO);
    env.storage()
        .instance()
        .get(&DataKey::Token)
        .ok_or(Error::NotInitialized)
}

fn read_shares(env: &Env, who: &Address) -> i128 {
    env.storage()
        .persistent()
        .get(&DataKey::Shares(who.clone()))
        .unwrap_or(0)
}

fn write_shares(env: &Env, who: &Address, amount: i128) {
    let key = DataKey::Shares(who.clone());
    env.storage().persistent().set(&key, &amount);
    env.storage()
        .persistent()
        .extend_ttl(&key, THRESHOLD, EXTEND_TO);
}

#[cfg(test)]
mod test;
