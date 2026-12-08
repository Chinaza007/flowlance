#![no_std]

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, token, Address, Env, String,
};

/// Longest memo accepted, in bytes.
pub const MAX_MEMO_LEN: u32 = 128;

const DAY_IN_LEDGERS: u32 = 17_280;
const TTL_THRESHOLD: u32 = 30 * DAY_IN_LEDGERS;
const TTL_EXTEND_TO: u32 = 120 * DAY_IN_LEDGERS;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Counter,
    Link(u64),
}

#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum LinkStatus {
    Active = 0,
    Paid = 1,
    /// Never stored: derived from `expires_at` when a link is read.
    Expired = 2,
    Cancelled = 3,
}

/// A one-time payment request.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PaymentLink {
    pub id: u64,
    pub creator: Address,
    pub recipient: Address,
    /// Token contract the link must be paid in.
    pub token: Address,
    /// Amount due, in the token's smallest unit.
    pub amount: i128,
    pub memo: String,
    /// Ledger timestamp from which the link is invalid; `0` means no expiry.
    pub expires_at: u64,
    pub status: LinkStatus,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    InvalidAmount = 1,
    NotFound = 2,
    AlreadyPaid = 3,
    Expired = 4,
    InvalidExpiry = 5,
    Cancelled = 6,
    MemoTooLong = 7,
}

#[contractevent]
pub struct LinkCreated {
    #[topic]
    pub creator: Address,
    #[topic]
    pub recipient: Address,
    pub id: u64,
}

#[contractevent]
pub struct LinkPaid {
    #[topic]
    pub payer: Address,
    #[topic]
    pub recipient: Address,
    pub id: u64,
    pub amount: i128,
}

#[contractevent]
pub struct LinkCancelled {
    #[topic]
    pub creator: Address,
    pub id: u64,
}

#[contract]
pub struct PaymentLinkContract;

#[contractimpl]
impl PaymentLinkContract {
    /// Create a payment link. Returns the numeric link ID.
    pub fn create(
        env: Env,
        creator: Address,
        recipient: Address,
        token: Address,
        amount: i128,
        memo: String,
        expires_at: u64,
    ) -> Result<u64, Error> {
        creator.require_auth();

        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        if memo.len() > MAX_MEMO_LEN {
            return Err(Error::MemoTooLong);
        }
        if expires_at != 0 && expires_at <= env.ledger().timestamp() {
            return Err(Error::InvalidExpiry);
        }

        let id = next_id(&env);
        save(
            &env,
            &PaymentLink {
                id,
                creator: creator.clone(),
                recipient: recipient.clone(),
                token,
                amount,
                memo,
                expires_at,
                status: LinkStatus::Active,
            },
        );

        LinkCreated {
            creator,
            recipient,
            id,
        }
        .publish(&env);
        Ok(id)
    }

    /// Pay a link: transfers its amount from `payer` to the recipient and closes it.
    pub fn pay(env: Env, payer: Address, link_id: u64) -> Result<(), Error> {
        payer.require_auth();

        let mut link = load_active(&env, link_id)?;
        link.status = LinkStatus::Paid;
        save(&env, &link);

        token::Client::new(&env, &link.token).transfer(&payer, &link.recipient, &link.amount);

        LinkPaid {
            payer,
            recipient: link.recipient,
            id: link.id,
            amount: link.amount,
        }
        .publish(&env);
        Ok(())
    }

    /// Cancel an unpaid link. Only the creator may cancel.
    pub fn cancel(env: Env, link_id: u64) -> Result<(), Error> {
        let mut link = load_active(&env, link_id)?;
        link.creator.require_auth();
        link.status = LinkStatus::Cancelled;
        save(&env, &link);

        LinkCancelled {
            creator: link.creator,
            id: link.id,
        }
        .publish(&env);
        Ok(())
    }

    /// Read a link, with its status as of the current ledger.
    pub fn get(env: Env, link_id: u64) -> Result<PaymentLink, Error> {
        load(&env, link_id)
    }
}

fn load(env: &Env, id: u64) -> Result<PaymentLink, Error> {
    let mut link: PaymentLink = env
        .storage()
        .persistent()
        .get(&DataKey::Link(id))
        .ok_or(Error::NotFound)?;

    if link.status == LinkStatus::Active
        && link.expires_at != 0
        && env.ledger().timestamp() >= link.expires_at
    {
        link.status = LinkStatus::Expired;
    }
    Ok(link)
}

fn load_active(env: &Env, id: u64) -> Result<PaymentLink, Error> {
    let link = load(env, id)?;
    match link.status {
        LinkStatus::Active => Ok(link),
        LinkStatus::Paid => Err(Error::AlreadyPaid),
        LinkStatus::Expired => Err(Error::Expired),
        LinkStatus::Cancelled => Err(Error::Cancelled),
    }
}

fn save(env: &Env, link: &PaymentLink) {
    let key = DataKey::Link(link.id);
    let storage = env.storage().persistent();
    storage.set(&key, link);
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
