#![no_std]

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, token, Address, Env,
};

const DAY_IN_LEDGERS: u32 = 17_280;
const TTL_THRESHOLD: u32 = 30 * DAY_IN_LEDGERS;
const TTL_EXTEND_TO: u32 = 120 * DAY_IN_LEDGERS;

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
    /// Token contract the subscription is paid in.
    pub token: Address,
    /// Amount per payment, in the token's smallest unit.
    pub amount: i128,
    /// Interval between payments, in seconds.
    pub interval: u64,
    /// Ledger timestamp from which the next payment can be charged.
    pub next_payment: u64,
    pub active: bool,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    InvalidAmount = 1,
    InvalidInterval = 2,
    NotFound = 3,
    NotDue = 4,
    AlreadyCancelled = 6,
}

#[contractevent]
pub struct Created {
    #[topic]
    pub subscriber: Address,
    #[topic]
    pub recipient: Address,
    pub id: u64,
}

#[contractevent]
pub struct Charged {
    #[topic]
    pub subscriber: Address,
    #[topic]
    pub recipient: Address,
    pub id: u64,
    pub amount: i128,
}

#[contractevent]
pub struct Cancelled {
    #[topic]
    pub subscriber: Address,
    #[topic]
    pub recipient: Address,
    pub id: u64,
}

#[contract]
pub struct RecurringContract;

#[contractimpl]
impl RecurringContract {
    /// Create a subscription. A `start_date` in the past means "starting now".
    ///
    /// The subscriber must separately `approve` this contract on `token`; that
    /// allowance caps what can ever be collected.
    pub fn create(
        env: Env,
        subscriber: Address,
        recipient: Address,
        token: Address,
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
        save(
            &env,
            &Subscription {
                id,
                subscriber: subscriber.clone(),
                recipient: recipient.clone(),
                token,
                amount,
                interval,
                next_payment: start_date.max(env.ledger().timestamp()),
                active: true,
            },
        );

        Created {
            subscriber,
            recipient,
            id,
        }
        .publish(&env);
        Ok(id)
    }

    /// Collect a due payment. Anyone may call this: the amount, recipient and
    /// schedule were all fixed by the subscriber at creation.
    ///
    /// Missed periods are skipped rather than billed retroactively.
    pub fn charge(env: Env, subscription_id: u64) -> Result<(), Error> {
        let mut sub = load(&env, subscription_id)?;
        if !sub.active {
            return Err(Error::AlreadyCancelled);
        }
        let now = env.ledger().timestamp();
        if now < sub.next_payment {
            return Err(Error::NotDue);
        }

        let periods = (now - sub.next_payment) / sub.interval + 1;
        sub.next_payment = periods
            .checked_mul(sub.interval)
            .and_then(|elapsed| sub.next_payment.checked_add(elapsed))
            .ok_or(Error::InvalidInterval)?;
        save(&env, &sub);

        token::Client::new(&env, &sub.token).transfer_from(
            &env.current_contract_address(),
            &sub.subscriber,
            &sub.recipient,
            &sub.amount,
        );

        Charged {
            subscriber: sub.subscriber,
            recipient: sub.recipient,
            id: sub.id,
            amount: sub.amount,
        }
        .publish(&env);
        Ok(())
    }

    /// Cancel an active subscription. Only the subscriber may cancel.
    pub fn cancel(env: Env, subscription_id: u64) -> Result<(), Error> {
        let mut sub = load(&env, subscription_id)?;
        sub.subscriber.require_auth();

        if !sub.active {
            return Err(Error::AlreadyCancelled);
        }
        sub.active = false;
        save(&env, &sub);

        Cancelled {
            subscriber: sub.subscriber,
            recipient: sub.recipient,
            id: sub.id,
        }
        .publish(&env);
        Ok(())
    }

    /// Read subscription state by ID.
    pub fn get(env: Env, subscription_id: u64) -> Result<Subscription, Error> {
        load(&env, subscription_id)
    }

    /// Returns true if a payment can be charged now.
    pub fn is_due(env: Env, subscription_id: u64) -> Result<bool, Error> {
        let sub = load(&env, subscription_id)?;
        Ok(sub.active && env.ledger().timestamp() >= sub.next_payment)
    }
}

fn load(env: &Env, id: u64) -> Result<Subscription, Error> {
    env.storage()
        .persistent()
        .get(&DataKey::Subscription(id))
        .ok_or(Error::NotFound)
}

fn save(env: &Env, sub: &Subscription) {
    let key = DataKey::Subscription(sub.id);
    let storage = env.storage().persistent();
    storage.set(&key, sub);
    storage.extend_ttl(&key, TTL_THRESHOLD, TTL_EXTEND_TO);
    env.storage()
        .instance()
        .extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO);
}

fn next_id(env: &Env) -> u64 {
    let key = DataKey::Counter;
    let current: u64 = env.storage().instance().get(&key).unwrap_or(0);
    let next = current + 1;
    env.storage().instance().set(&key, &next);
    next
}

#[cfg(test)]
mod test;
