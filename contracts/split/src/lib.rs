#![no_std]

use soroban_sdk::{contract, contracterror, contractimpl, contracttype, token, Address, Env, Vec};

/// Percentage shares use basis points (1 bp = 0.01%, 10_000 = 100%).
pub const BASIS_POINTS: i128 = 10_000;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Counter,
    Split(u64),
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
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
        validate_recipients(&recipients, &mode)?;

        let id = next_id(&env);
        let plan = SplitPlan {
            id,
            creator: creator.clone(),
            recipients,
            mode,
            executed: false,
        };
        env.storage().persistent().set(&DataKey::Split(id), &plan);
        Ok(id)
    }

    /// Atomically distribute `total_amount` of `token` from `payer` to all recipients.
    pub fn execute(
        env: Env,
        payer: Address,
        split_id: u64,
        token: Address,
        total_amount: i128,
    ) -> Result<(), Error> {
        payer.require_auth();

        if total_amount <= 0 {
            return Err(Error::InvalidAmount);
        }

        let mut plan: SplitPlan = env
            .storage()
            .persistent()
            .get(&DataKey::Split(split_id))
            .ok_or(Error::NotFound)?;

        if plan.executed {
            return Err(Error::AlreadyExecuted);
        }

        validate_recipients(&plan.recipients, &plan.mode)?;
        let amounts = compute_amounts(&env, &plan.recipients, &plan.mode, total_amount)?;

        let token_client = token::Client::new(&env, &token);
        for i in 0..amounts.len() {
            let recipient = plan.recipients.get(i).unwrap();
            let amount = amounts.get(i).unwrap();
            if amount > 0 {
                token_client.transfer(&payer, &recipient.address, &amount);
            }
        }

        plan.executed = true;
        env.storage().persistent().set(&DataKey::Split(split_id), &plan);
        Ok(())
    }

    pub fn get(env: Env, split_id: u64) -> Result<SplitPlan, Error> {
        env.storage()
            .persistent()
            .get(&DataKey::Split(split_id))
            .ok_or(Error::NotFound)
    }
}

fn next_id(env: &Env) -> u64 {
    let key = DataKey::Counter;
    let current: u64 = env.storage().instance().get(&key).unwrap_or(0);
    let next = current + 1;
    env.storage().instance().set(&key, &next);
    next
}

fn validate_recipients(recipients: &Vec<Recipient>, mode: &SplitMode) -> Result<(), Error> {
    if recipients.is_empty() {
        return Err(Error::EmptyRecipients);
    }

    let mut sum: i128 = 0;
    for r in recipients.iter() {
        if r.share <= 0 {
            return Err(Error::InvalidShare);
        }
        sum = sum
            .checked_add(r.share)
            .ok_or(Error::InvalidTotal)?;
    }

    match mode {
        SplitMode::Percentage => {
            if sum != BASIS_POINTS {
                return Err(Error::InvalidTotal);
            }
        }
        SplitMode::Fixed => {
            if sum <= 0 {
                return Err(Error::InvalidTotal);
            }
        }
    }
    Ok(())
}

/// Compute per-recipient transfer amounts. Remainder from rounding goes to the last recipient.
pub fn compute_amounts(
    env: &Env,
    recipients: &Vec<Recipient>,
    mode: &SplitMode,
    total_amount: i128,
) -> Result<Vec<i128>, Error> {
    let len = recipients.len();
    if len == 0 {
        return Err(Error::EmptyRecipients);
    }

    let mut amounts: Vec<i128> = Vec::new(env);
    let mut distributed: i128 = 0;

    match mode {
        SplitMode::Percentage => {
            for (i, r) in recipients.iter().enumerate() {
                let amount = if i + 1 == len {
                    total_amount - distributed
                } else {
                    total_amount * r.share / BASIS_POINTS
                };
                amounts.push_back(amount);
                distributed = distributed
                    .checked_add(amount)
                    .ok_or(Error::InvalidTotal)?;
            }
        }
        SplitMode::Fixed => {
            let fixed_total: i128 = recipients
                .iter()
                .map(|r| r.share)
                .fold(0i128, |acc, s| acc.checked_add(s).unwrap_or(0));

            if fixed_total != total_amount {
                return Err(Error::InvalidTotal);
            }
            for r in recipients.iter() {
                amounts.push_back(r.share);
            }
        }
    }
    Ok(amounts)
}

mod test;
