#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env};

fn setup() -> (Env, Address, RecurringContractClient<'static>) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(RecurringContract, ());
    let client = RecurringContractClient::new(&env, &contract_id);
    let subscriber = Address::generate(&env);
    (env, subscriber, client)
}

#[test]
fn create_subscription() {
    let (env, subscriber, client) = setup();
    let recipient = Address::generate(&env);

    let id = client
        .create(&subscriber, &recipient, &1_000_000i128, &2_592_000u64, &1_700_000_000u64)
        .unwrap();

    assert_eq!(id, 1);
    let sub = client.get(&id).unwrap();
    assert_eq!(sub.amount, 1_000_000);
    assert_eq!(sub.interval, 2_592_000);
    assert!(sub.active);
    assert_eq!(sub.subscriber, subscriber);
    assert_eq!(sub.recipient, recipient);
}

#[test]
fn cancel_subscription() {
    let (env, subscriber, client) = setup();
    let recipient = Address::generate(&env);

    let id = client
        .create(&subscriber, &recipient, &500i128, &86_400u64, &1_700_000_000u64)
        .unwrap();

    client.cancel(&subscriber, &id).unwrap();
    let sub = client.get(&id).unwrap();
    assert!(!sub.active);
}

#[test]
#[should_panic(expected = "Error(Contract, #1)")]
fn reject_zero_amount() {
    let (env, subscriber, client) = setup();
    let recipient = Address::generate(&env);
    let _ = client.create(&subscriber, &recipient, &0i128, &86_400u64, &1u64);
}

#[test]
#[should_panic(expected = "Error(Contract, #2)")]
fn reject_zero_interval() {
    let (env, subscriber, client) = setup();
    let recipient = Address::generate(&env);
    let _ = client.create(&subscriber, &recipient, &100i128, &0u64, &1u64);
}

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn cancel_unknown_subscription() {
    let (_, subscriber, client) = setup();
    let _ = client.cancel(&subscriber, &999u64);
}

#[test]
#[should_panic(expected = "Error(Contract, #6)")]
fn cancel_twice() {
    let (env, subscriber, client) = setup();
    let recipient = Address::generate(&env);
    let id = client
        .create(&subscriber, &recipient, &100i128, &86_400u64, &1u64)
        .unwrap();
    client.cancel(&subscriber, &id).unwrap();
    let _ = client.cancel(&subscriber, &id);
}

#[test]
#[should_panic(expected = "Error(Contract, #5)")]
fn cancel_by_non_subscriber() {
    let (env, subscriber, client) = setup();
    let recipient = Address::generate(&env);
    let impostor = Address::generate(&env);
    let id = client
        .create(&subscriber, &recipient, &100i128, &86_400u64, &1u64)
        .unwrap();
    let _ = client.cancel(&impostor, &id);
}

#[test]
fn is_due_on_interval_boundary() {
    let (env, subscriber, client) = setup();
    let recipient = Address::generate(&env);
    let start = 1_700_000_000u64;
    let interval = 86_400u64;
    let id = client
        .create(&subscriber, &recipient, &100i128, &interval, &start)
        .unwrap();

    assert!(!client.is_due(&id, &(start - 1)).unwrap());
    assert!(client.is_due(&id, &start).unwrap());
    assert!(client.is_due(&id, &(start + interval)).unwrap());
}
