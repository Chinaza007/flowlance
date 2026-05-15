#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env, String};

fn setup() -> (Env, Address, PaymentLinkContractClient<'static>) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(PaymentLinkContract, ());
    let client = PaymentLinkContractClient::new(&env, &contract_id);
    let creator = Address::generate(&env);
    (env, creator, client)
}

#[test]
fn create_and_resolve() {
    let (env, creator, client) = setup();
    let recipient = Address::generate(&env);
    let memo = String::from_str(&env, "Invoice #1042");

    let id = client
        .create(
            &creator,
            &recipient,
            &250_000_000i128,
            &memo,
            &0u64,
        )
        .unwrap();

    let view = client.resolve(&id, &1_700_000_000u64).unwrap();
    assert_eq!(view.amount, 250_000_000);
    assert_eq!(view.recipient, recipient);
    assert_eq!(view.memo, memo);
    assert_eq!(view.status, LinkStatus::Active);
}

#[test]
fn expiry_on_resolve() {
    let (env, creator, client) = setup();
    let recipient = Address::generate(&env);
    let expires = 1_800_000_000u64;

    let id = client
        .create(
            &creator,
            &recipient,
            &100i128,
            &String::from_str(&env, "donation"),
            &expires,
        )
        .unwrap();

    client.resolve(&id, &(expires - 1)).unwrap();

    let result = client.try_resolve(&id, &expires);
    assert_eq!(result, Err(Ok(Error::Expired)));
}

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn prevent_double_use() {
    let (env, creator, client) = setup();
    let recipient = Address::generate(&env);

    let id = client
        .create(
            &creator,
            &recipient,
            &50i128,
            &String::from_str(&env, "tip"),
            &0u64,
        )
        .unwrap();

    client.mark_used(&creator, &id).unwrap();
    let _ = client.resolve(&id, &1u64);
}

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn mark_used_twice() {
    let (env, creator, client) = setup();
    let recipient = Address::generate(&env);
    let id = client
        .create(
            &creator,
            &recipient,
            &50i128,
            &String::from_str(&env, "tip"),
            &0u64,
        )
        .unwrap();
    client.mark_used(&creator, &id).unwrap();
    let _ = client.mark_used(&creator, &id);
}

#[test]
#[should_panic(expected = "Error(Contract, #1)")]
fn reject_zero_amount() {
    let (env, creator, client) = setup();
    let recipient = Address::generate(&env);
    let _ = client.create(
        &creator,
        &recipient,
        &0i128,
        &String::from_str(&env, "bad"),
        &0u64,
    );
}

#[test]
#[should_panic(expected = "Error(Contract, #2)")]
fn resolve_unknown_link() {
    let (_, _, client) = setup();
    let _ = client.resolve(&999u64, &1u64);
}

#[test]
fn link_id_hex_for_sdk_urls() {
    let (env, creator, client) = setup();
    let recipient = Address::generate(&env);
    let id = client
        .create(
            &creator,
            &recipient,
            &1i128,
            &String::from_str(&env, "x"),
            &0u64,
        )
        .unwrap();
    let view = client.resolve(&id, &0u64).unwrap();
    assert_eq!(view.id, id);
    assert_eq!(view.link_id_hex.len(), 16);
}
