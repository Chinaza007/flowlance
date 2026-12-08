#![no_std]

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, token, Address, Env, Vec,
};

/// Percentage shares use basis points (1 bp = 0.01%, 10_000 = 100%).
pub const BASIS_POINTS: i128 = 10_000;
/// Keeps `execute` within per-transaction resource limits.
pub const MAX_RECIPIENTS: u32 = 20;

const DAY_IN_LEDGERS: u32 = 17_280;
const TTL_THRESHOLD: u32 = 30 * DAY_IN_LEDGERS;
const TTL_EXTEND_TO: u32 = 120 * DAY_IN_LEDGERS;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Counter,
    Split(u64),
}

#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum SplitMode {
    Percentage = 0,
    Fixed = 1,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Recipient {
    pub address: Address,
    /// Percentage mode: basis points (sum must equal 10_000).
    /// Fixed mode: absolute amount in token smallest units (sum must equal total on execute).
    pub share: i128,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SplitPlan {
    pub id: u64,
    pub creator: Address,
    pub recipients: Vec<Recipient>,
    pub mode: SplitMode,
    pub executed: bool,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    EmptyRecipients = 1,
    InvalidShare = 2,
    InvalidTotal = 3,
    NotFound = 4,
    AlreadyExecuted = 5,
    InvalidAmount = 7,
    TooManyRecipients = 8,
}

#[contractevent]
pub struct Created {
    #[topic]
    pub creator: Address,
    pub id: u64,
}

#[contractevent]
pub struct Executed {
    #[topic]
    pub creator: Address,
    #[topic]
    pub token: Address,
    pub id: u64,
    pub total_amount: i128,
}

#[contract]
pub struct SplitContract;

#[contractimpl]
impl SplitContract {
    /// Register a split plan. Validates that shares sum correctly for the chosen mode.
    pub fn create(
        env: Env,
        creator: Address,
        recipients: Vec<Recipient>,
        mode: SplitMode,
    ) -> Result<u64, Error> {
        creator.require_auth();
        validate_recipients(&recipients, mode)?;

        let id = next_id(&env);
        save(
            &env,
            &SplitPlan {
                id,
                creator: creator.clone(),
                recipients,
                mode,
                executed: false,
            },
        );

        Created { creator, id }.publish(&env);
        Ok(id)
    }

    /// Atomically distribute `total_amount` of `token` from the plan's creator
    /// to all recipients. Each plan can be executed once, by its creator only:
    /// otherwise a third party could use it up with a dust payment.
    pub fn execute(
        env: Env,
        split_id: u64,
        token: Address,
        total_amount: i128,
    ) -> Result<(), Error> {
        let mut plan = load(&env, split_id)?;
        plan.creator.require_auth();

        if total_amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        if plan.executed {
            return Err(Error::AlreadyExecuted);
        }

        let amounts = compute_amounts(&env, &plan.recipients, plan.mode, total_amount)?;
        plan.executed = true;
        save(&env, &plan);

        let token_client = token::Client::new(&env, &token);
        for (recipient, amount) in plan.recipients.iter().zip(amounts.iter()) {
            if amount > 0 {
                token_client.transfer(&plan.creator, &recipient.address, &amount);
            }
        }

        Executed {
            creator: plan.creator,
            token,
            id: split_id,
            total_amount,
        }
        .publish(&env);
        Ok(())
    }

    pub fn get(env: Env, split_id: u64) -> Result<SplitPlan, Error> {
        load(&env, split_id)
    }
}

fn load(env: &Env, id: u64) -> Result<SplitPlan, Error> {
    env.storage()
        .persistent()
        .get(&DataKey::Split(id))
        .ok_or(Error::NotFound)
}

fn save(env: &Env, plan: &SplitPlan) {
    let key = DataKey::Split(plan.id);
    let storage = env.storage().persistent();
    storage.set(&key, plan);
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

fn validate_recipients(recipients: &Vec<Recipient>, mode: SplitMode) -> Result<(), Error> {
    if recipients.is_empty() {
        return Err(Error::EmptyRecipients);
    }
    if recipients.len() > MAX_RECIPIENTS {
        return Err(Error::TooManyRecipients);
    }
    let sum = sum_shares(recipients)?;
    if mode == SplitMode::Percentage && sum != BASIS_POINTS {
        return Err(Error::InvalidTotal);
    }
    Ok(())
}

fn sum_shares(recipients: &Vec<Recipient>) -> Result<i128, Error> {
    let mut sum: i128 = 0;
    for r in recipients.iter() {
        if r.share <= 0 {
            return Err(Error::InvalidShare);
        }
        sum = sum.checked_add(r.share).ok_or(Error::InvalidTotal)?;
    }
    Ok(sum)
}

/// Compute per-recipient transfer amounts. Remainder from rounding goes to the last recipient.
fn compute_amounts(
    env: &Env,
    recipients: &Vec<Recipient>,
    mode: SplitMode,
    total_amount: i128,
) -> Result<Vec<i128>, Error> {
    let mut amounts: Vec<i128> = Vec::new(env);

    match mode {
        SplitMode::Percentage => {
            let last = recipients.len() - 1;
            let mut remaining = total_amount;
            for r in recipients.iter().take(last as usize) {
                let amount = total_amount
                    .checked_mul(r.share)
                    .ok_or(Error::InvalidAmount)?
                    / BASIS_POINTS;
                amounts.push_back(amount);
                remaining -= amount;
            }
            amounts.push_back(remaining);
        }
        SplitMode::Fixed => {
            if sum_shares(recipients)? != total_amount {
                return Err(Error::InvalidTotal);
            }
            for r in recipients.iter() {
                amounts.push_back(r.share);
            }
        }
    }
    Ok(amounts)
}

#[cfg(test)]
mod test;
