#![no_std]

use soroban_sdk::{contract, contracterror, contractimpl, contracttype, Address, BytesN, Env, String};

/// Base URL path segment used by the SDK: `https://pay.flowlance.xyz/l/{id}`.
pub const LINK_PATH_PREFIX: &str = "l";

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Counter,
    Link(u64),
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LinkStatus {
    Active = 0,
    Used = 1,
    Expired = 2,
}

/// Payment link metadata stored on-chain.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PaymentLink {
    pub id: u64,
    pub creator: Address,
    pub recipient: Address,
    pub amount: i128,
    pub memo: String,
    /// Unix timestamp after which the link is invalid; `0` means no expiry.
    pub expires_at: u64,
    pub status: LinkStatus,
}

/// Resolved link view returned to SDK consumers.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PaymentLinkView {
    pub id: u64,
    pub recipient: Address,
    pub amount: i128,
    pub memo: String,
    pub expires_at: u64,
    pub status: LinkStatus,
    /// Hex-encoded link id for URL construction (`https://pay.flowlance.xyz/l/{link_id_hex}`).
    pub link_id_hex: BytesN<16>,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    InvalidAmount = 1,
    NotFound = 2,
    AlreadyUsed = 3,
    Expired = 4,
    Unauthorized = 5,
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
        amount: i128,
        memo: String,
        expires_at: u64,
    ) -> Result<u64, Error> {
        creator.require_auth();

        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }

        let id = next_id(&env);
        let link = PaymentLink {
            id,
            creator: creator.clone(),
            recipient,
            amount,
            memo,
            expires_at,
            status: LinkStatus::Active,
        };
        env.storage().persistent().set(&DataKey::Link(id), &link);
        Ok(id)
    }

    /// Resolve link metadata. Marks expired links when `now >= expires_at`.
    pub fn resolve(env: Env, link_id: u64, now: u64) -> Result<PaymentLinkView, Error> {
        let mut link: PaymentLink = env
            .storage()
            .persistent()
            .get(&DataKey::Link(link_id))
            .ok_or(Error::NotFound)?;

        if link.status == LinkStatus::Active
            && link.expires_at > 0
            && now >= link.expires_at
        {
            link.status = LinkStatus::Expired;
            env.storage().persistent().set(&DataKey::Link(link_id), &link);
        }

        if link.status == LinkStatus::Used {
            return Err(Error::AlreadyUsed);
        }
        if link.status == LinkStatus::Expired {
            return Err(Error::Expired);
        }

        Ok(to_view(&env, &link))
    }

    /// Mark a link as used after payment (prevents double-spend of the link).
    pub fn mark_used(env: Env, caller: Address, link_id: u64) -> Result<(), Error> {
        caller.require_auth();

        let mut link: PaymentLink = env
            .storage()
            .persistent()
            .get(&DataKey::Link(link_id))
            .ok_or(Error::NotFound)?;

        if link.creator != caller && link.recipient != caller {
            return Err(Error::Unauthorized);
        }
        if link.status == LinkStatus::Used {
            return Err(Error::AlreadyUsed);
        }
        if link.status == LinkStatus::Expired {
            return Err(Error::Expired);
        }

        link.status = LinkStatus::Used;
        env.storage().persistent().set(&DataKey::Link(link_id), &link);
        Ok(())
    }

    pub fn get(env: Env, link_id: u64) -> Result<PaymentLink, Error> {
        env.storage()
            .persistent()
            .get(&DataKey::Link(link_id))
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

fn to_view(env: &Env, link: &PaymentLink) -> PaymentLinkView {
    PaymentLinkView {
        id: link.id,
        recipient: link.recipient.clone(),
        amount: link.amount,
        memo: link.memo.clone(),
        expires_at: link.expires_at,
        status: link.status.clone(),
        link_id_hex: id_to_bytes(env, link.id),
    }
}

fn id_to_bytes(env: &Env, id: u64) -> BytesN<16> {
    let mut bytes = [0u8; 16];
    bytes[8..16].copy_from_slice(&id.to_be_bytes());
    BytesN::from_array(env, &bytes)
}

mod test;
