#![no_std]
//! A shop checkout with a stray authorization. DO NOT COPY: `pay` never checks the buyer.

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
    /// Prices must be greater than zero.
    InvalidPrice = 1,
    /// An order with this id was already opened.
    AlreadyOpen = 2,
    /// No order has this id.
    UnknownOrder = 3,
    /// The order was already paid.
    AlreadyPaid = 4,
    /// The contract has no shop configured.
    NotInitialized = 5,
}

#[contracttype]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shop {
    pub token: Address,
    pub merchant: Address,
}

#[contracttype]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Order {
    pub price: i128,
    pub paid: bool,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    /// Token and merchant. Instance storage: read on every call and never grows.
    Shop,
    /// One order. Persistent storage: a lost entry would let an order be opened and paid twice.
    Order(u64),
}

#[contractevent]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opened {
    #[topic]
    pub order: u64,
    pub price: i128,
}

#[contractevent]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Paid {
    #[topic]
    pub order: u64,
    #[topic]
    pub buyer: Address,
    pub price: i128,
}

#[contract]
pub struct CheckoutLoose;

#[contractimpl]
impl CheckoutLoose {
    pub fn __constructor(env: Env, token: Address, merchant: Address) {
        env.storage()
            .instance()
            .set(&DataKey::Shop, &Shop { token, merchant });
    }

    /// Open an order at a price. Only the merchant can do this.
    pub fn open(env: Env, order: u64, price: i128) -> Result<(), Error> {
        read_shop(&env)?.merchant.require_auth();
        if price <= 0 {
            return Err(Error::InvalidPrice);
        }
        if env.storage().persistent().has(&DataKey::Order(order)) {
            return Err(Error::AlreadyOpen);
        }
        write_order(&env, order, &Order { price, paid: false });
        Opened { order, price }.publish(&env);
        Ok(())
    }

    /// Pay for an order. The money goes straight from the buyer to the merchant.
    pub fn pay(env: Env, buyer: Address, order: u64) -> Result<(), Error> {
        // Missing on purpose: `buyer.require_auth()`. The buyer's authorization then starts at the
        // token's `transfer`, which says nothing about the order being paid.
        let shop = read_shop(&env)?;
        let mut entry = read_order(&env, order).ok_or(Error::UnknownOrder)?;
        if entry.paid {
            return Err(Error::AlreadyPaid);
        }
        TokenClient::new(&env, &shop.token).transfer(&buyer, &shop.merchant, &entry.price);
        entry.paid = true;
        write_order(&env, order, &entry);
        Paid {
            order,
            buyer,
            price: entry.price,
        }
        .publish(&env);
        Ok(())
    }

    /// Whether an order exists and has been paid.
    pub fn is_paid(env: Env, order: u64) -> bool {
        read_order(&env, order).is_some_and(|entry| entry.paid)
    }
}

fn read_shop(env: &Env) -> Result<Shop, Error> {
    env.storage().instance().extend_ttl(THRESHOLD, EXTEND_TO);
    env.storage()
        .instance()
        .get(&DataKey::Shop)
        .ok_or(Error::NotInitialized)
}

fn read_order(env: &Env, order: u64) -> Option<Order> {
    env.storage().persistent().get(&DataKey::Order(order))
}

fn write_order(env: &Env, order: u64, entry: &Order) {
    let key = DataKey::Order(order);
    env.storage().persistent().set(&key, entry);
    env.storage()
        .persistent()
        .extend_ttl(&key, THRESHOLD, EXTEND_TO);
}

#[cfg(test)]
mod test;
