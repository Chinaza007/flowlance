#![no_std]

use soroban_sdk::{contract, contracterror, contractimpl, contracttype, Address, Env};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Counter,
    Subscription(u64),
}

/// On-chain subscription record.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Subscription {
    pub id: u64,
    pub subscriber: Address,
    pub recipient: Address,
    pub amount: i128,
    /// Interval between payments, in seconds.
    pub interval: u64,
    /// Unix timestamp when the schedule starts.
    pub start_date: u64,
    pub active: bool,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    InvalidAmount = 1,
    InvalidInterval = 2,
    NotFound = 3,
    Unauthorized = 5,
    AlreadyCancelled = 6,
}

#[contract]
pub struct RecurringContract;

#[contractimpl]
impl RecurringContract {
    /// Create a new recurring payment subscription.
    pub fn create(
        env: Env,
        subscriber: Address,
        recipient: Address,
        amount: i128,
        interval: u64,
        start_date: u64,
    ) -> Result<u64, Error> {
        subscriber.require_auth();

        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        if interval == 0 {
            return Err(Error::InvalidInterval);
        }

        let id = next_id(&env);
        let subscription = Subscription {
            id,
            subscriber: subscriber.clone(),
            recipient,
            amount,
            interval,
            start_date,
            active: true,
        };

        env.storage()
            .persistent()
            .set(&DataKey::Subscription(id), &subscription);

        Ok(id)
    }

    /// Cancel an active subscription. Only the subscriber may cancel.
    pub fn cancel(env: Env, subscriber: Address, subscription_id: u64) -> Result<(), Error> {
        subscriber.require_auth();

        let mut sub: Subscription = env
            .storage()
            .persistent()
            .get(&DataKey::Subscription(subscription_id))
            .ok_or(Error::NotFound)?;

        if sub.subscriber != subscriber {
            return Err(Error::Unauthorized);
        }
        if !sub.active {
            return Err(Error::AlreadyCancelled);
        }

        sub.active = false;
        env.storage()
            .persistent()
            .set(&DataKey::Subscription(subscription_id), &sub);

        Ok(())
    }

    /// Read subscription state by ID.
    pub fn get(env: Env, subscription_id: u64) -> Result<Subscription, Error> {
        env.storage()
            .persistent()
            .get(&DataKey::Subscription(subscription_id))
            .ok_or(Error::NotFound)
    }

    /// Returns true if `timestamp` falls on a scheduled payment boundary.
    pub fn is_due(env: Env, subscription_id: u64, timestamp: u64) -> Result<bool, Error> {
        let sub = Self::get(env, subscription_id)?;
        if !sub.active || timestamp < sub.start_date {
            return Ok(false);
        }
        let elapsed = timestamp - sub.start_date;
        Ok(elapsed % sub.interval == 0)
    }
}

fn next_id(env: &Env) -> u64 {
    let key = DataKey::Counter;
    let current: u64 = env.storage().instance().get(&key).unwrap_or(0);
    let next = current + 1;
    env.storage().instance().set(&key, &next);
    next
}

mod test;
