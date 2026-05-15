#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, token, Address, Env};

fn setup() -> (Env, Address, SplitContractClient<'static>) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(SplitContract, ());
    let client = SplitContractClient::new(&env, &contract_id);
    let creator = Address::generate(&env);
    (env, creator, client)
}

fn pct_recipients(env: &Env, a: &Address, b: &Address) -> Vec<Recipient> {
    let mut v = Vec::new(env);
    v.push_back(Recipient {
        address: a.clone(),
        share: 6_000,
    });
    v.push_back(Recipient {
        address: b.clone(),
        share: 4_000,
    });
    v
}

#[test]
fn create_percentage_split() {
    let (env, creator, client) = setup();
    let a = Address::generate(&env);
    let b = Address::generate(&env);
    let recipients = pct_recipients(&env, &a, &b);

    let id = client
        .create(&creator, &recipients, &SplitMode::Percentage)
        .unwrap();
    let plan = client.get(&id).unwrap();
    assert_eq!(plan.recipients.len(), 2);
    assert!(!plan.executed);
}

#[test]
fn execute_distributes_atomically() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let token_contract = env.register_stellar_asset_contract_v2(admin.clone());
    let token_id = token_contract.address();
    let token_client = token::Client::new(&env, &token_id);
    let sac = token::StellarAssetClient::new(&env, &token_id);
    sac.mint(&admin, &10_000i128);

    let contract_id = env.register(SplitContract, ());
    let client = SplitContractClient::new(&env, &contract_id);
    let creator = admin.clone();
    let r1 = Address::generate(&env);
    let r2 = Address::generate(&env);
    let recipients = pct_recipients(&env, &r1, &r2);

    let id = client
        .create(&creator, &recipients, &SplitMode::Percentage)
        .unwrap();

    client
        .execute(&creator, &id, &token_id, &1_000i128)
        .unwrap();

    assert_eq!(token_client.balance(&r1), 600);
    assert_eq!(token_client.balance(&r2), 400);
    assert!(client.get(&id).unwrap().executed);
}

#[test]
fn rounding_remainder_to_last_recipient() {
    let env = Env::default();
    let a = Address::generate(&env);
    let b = Address::generate(&env);
    let c = Address::generate(&env);
    let mut recipients = Vec::new(&env);
    recipients.push_back(Recipient {
        address: a,
        share: 3333,
    });
    recipients.push_back(Recipient {
        address: b,
        share: 3333,
    });
    recipients.push_back(Recipient {
        address: c,
        share: 3334,
    });

    let amounts =
        compute_amounts(&env, &recipients, &SplitMode::Percentage, 100i128).unwrap();
    let sum: i128 = (0..amounts.len()).map(|i| amounts.get(i).unwrap()).sum();
    assert_eq!(sum, 100);
    assert_eq!(amounts.get(2).unwrap(), 34);
}

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn reject_percentage_not_100_percent() {
    let (env, creator, client) = setup();
    let a = Address::generate(&env);
    let mut recipients = Vec::new(&env);
    recipients.push_back(Recipient {
        address: a,
        share: 5_000,
    });
    let _ = client.create(&creator, &recipients, &SplitMode::Percentage);
}

#[test]
#[should_panic(expected = "Error(Contract, #2)")]
fn reject_zero_share() {
    let (env, creator, client) = setup();
    let a = Address::generate(&env);
    let b = Address::generate(&env);
    let mut recipients = Vec::new(&env);
    recipients.push_back(Recipient {
        address: a.clone(),
        share: 10_000,
    });
    recipients.push_back(Recipient {
        address: b,
        share: 0,
    });
    let _ = client.create(&creator, &recipients, &SplitMode::Percentage);
}

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn execute_fixed_with_wrong_total() {
    let (env, creator, client) = setup();
    let admin = Address::generate(&env);
    let token_id = env.register_stellar_asset_contract_v2(admin).address();
    let a = Address::generate(&env);
    let mut recipients = Vec::new(&env);
    recipients.push_back(Recipient {
        address: a,
        share: 700,
    });

    let id = client
        .create(&creator, &recipients, &SplitMode::Fixed)
        .unwrap();
    let _ = client.execute(&creator, &id, &token_id, &1_000i128);
}

#[test]
fn execute_fixed_split() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let token_id = env.register_stellar_asset_contract_v2(admin.clone()).address();
    let sac = token::StellarAssetClient::new(&env, &token_id);
    sac.mint(&admin, &5_000i128);

    let contract_id = env.register(SplitContract, ());
    let client = SplitContractClient::new(&env, &contract_id);
    let r1 = Address::generate(&env);
    let r2 = Address::generate(&env);
    let mut recipients = Vec::new(&env);
    recipients.push_back(Recipient {
        address: r1.clone(),
        share: 300,
    });
    recipients.push_back(Recipient {
        address: r2.clone(),
        share: 700,
    });

    let id = client
        .create(&admin, &recipients, &SplitMode::Fixed)
        .unwrap();
    client
        .execute(&admin, &id, &token_id, &1_000i128)
        .unwrap();

    let token_client = token::Client::new(&env, &token_id);
    assert_eq!(token_client.balance(&r1), 300);
    assert_eq!(token_client.balance(&r2), 700);
}
