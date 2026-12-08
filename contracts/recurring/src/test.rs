use super::*;
use soroban_sdk::testutils::{Address as _, Ledger as _, MockAuth, MockAuthInvoke};
use soroban_sdk::IntoVal;

const START: u64 = 1_700_000_000;
const DAY: u64 = 86_400;

struct Setup {
    env: Env,
    client: RecurringContractClient<'static>,
    token: token::Client<'static>,
    subscriber: Address,
    recipient: Address,
}

/// Subscriber holds 1_000 tokens and has approved the contract for 500.
fn setup() -> Setup {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().set_timestamp(START);

    let client = RecurringContractClient::new(&env, &env.register(RecurringContract, ()));
    let admin = Address::generate(&env);
    let token_id = env.register_stellar_asset_contract_v2(admin).address();
    let token = token::Client::new(&env, &token_id);
    let subscriber = Address::generate(&env);
    let recipient = Address::generate(&env);

    token::StellarAssetClient::new(&env, &token_id).mint(&subscriber, &1_000);
    token.approve(&subscriber, &client.address, &500, &10_000);

    Setup {
        env,
        client,
        token,
        subscriber,
        recipient,
    }
}

impl Setup {
    fn create(&self, amount: i128, start: u64) -> u64 {
        self.client.create(
            &self.subscriber,
            &self.recipient,
            &self.token.address,
            &amount,
            &DAY,
            &start,
        )
    }
}

#[test]
fn create_stores_subscription() {
    let s = setup();
    let id = s.create(100, START + DAY);
    let sub = s.client.get(&id);
    assert_eq!(id, 1);
    assert_eq!(sub.subscriber, s.subscriber);
    assert_eq!(sub.recipient, s.recipient);
    assert_eq!(sub.amount, 100);
    assert_eq!(sub.next_payment, START + DAY);
    assert!(sub.active);
}

#[test]
fn ids_increment() {
    let s = setup();
    assert_eq!(s.create(100, START), 1);
    assert_eq!(s.create(100, START), 2);
}

#[test]
fn past_start_date_means_now() {
    let s = setup();
    let id = s.create(100, 0);
    assert_eq!(s.client.get(&id).next_payment, START);
}

#[test]
fn create_rejects_bad_input() {
    let s = setup();
    let try_create = |amount: i128, interval: u64| {
        s.client.try_create(
            &s.subscriber,
            &s.recipient,
            &s.token.address,
            &amount,
            &interval,
            &START,
        )
    };
    assert_eq!(try_create(0, DAY), Err(Ok(Error::InvalidAmount)));
    assert_eq!(try_create(-1, DAY), Err(Ok(Error::InvalidAmount)));
    assert_eq!(try_create(1, 0), Err(Ok(Error::InvalidInterval)));
}

#[test]
fn charge_transfers_once_per_interval() {
    let s = setup();
    let id = s.create(100, START);

    s.client.charge(&id);
    assert_eq!(s.token.balance(&s.recipient), 100);
    assert_eq!(s.token.balance(&s.subscriber), 900);

    assert!(!s.client.is_due(&id));
    assert_eq!(s.client.try_charge(&id), Err(Ok(Error::NotDue)));

    s.env.ledger().set_timestamp(START + DAY);
    assert!(s.client.is_due(&id));
    s.client.charge(&id);
    assert_eq!(s.token.balance(&s.recipient), 200);
}

#[test]
fn charge_needs_no_signature_from_caller() {
    let s = setup();
    let id = s.create(100, START);
    s.env.set_auths(&[]);
    s.client.charge(&id);
    assert_eq!(s.token.balance(&s.recipient), 100);
}

#[test]
fn charge_before_start_fails() {
    let s = setup();
    let id = s.create(100, START + DAY);
    assert!(!s.client.is_due(&id));
    assert_eq!(s.client.try_charge(&id), Err(Ok(Error::NotDue)));
}

#[test]
fn missed_periods_are_not_billed() {
    let s = setup();
    let id = s.create(100, START);

    s.env.ledger().set_timestamp(START + 3 * DAY + 10);
    s.client.charge(&id);
    assert_eq!(s.token.balance(&s.recipient), 100);
    assert_eq!(s.client.try_charge(&id), Err(Ok(Error::NotDue)));
    // The schedule stays anchored to the start date.
    assert_eq!(s.client.get(&id).next_payment, START + 4 * DAY);
}

#[test]
fn charge_beyond_allowance_fails_and_stays_due() {
    let s = setup();
    let id = s.create(501, START);
    assert!(s.client.try_charge(&id).is_err());
    assert_eq!(s.token.balance(&s.recipient), 0);
    assert!(s.client.is_due(&id));
}

#[test]
fn cancel_stops_charges() {
    let s = setup();
    let id = s.create(100, START);
    s.client.cancel(&id);

    assert!(!s.client.get(&id).active);
    assert!(!s.client.is_due(&id));
    assert_eq!(s.client.try_charge(&id), Err(Ok(Error::AlreadyCancelled)));
    assert_eq!(s.client.try_cancel(&id), Err(Ok(Error::AlreadyCancelled)));
}

#[test]
fn only_subscriber_can_cancel() {
    let s = setup();
    let id = s.create(100, START);
    let impostor = Address::generate(&s.env);

    s.env.mock_auths(&[MockAuth {
        address: &impostor,
        invoke: &MockAuthInvoke {
            contract: &s.client.address,
            fn_name: "cancel",
            args: (id,).into_val(&s.env),
            sub_invokes: &[],
        },
    }]);
    assert!(s.client.try_cancel(&id).is_err());
    assert!(s.client.get(&id).active);
}

#[test]
fn unknown_subscription() {
    let s = setup();
    assert_eq!(s.client.try_get(&999), Err(Ok(Error::NotFound)));
    assert_eq!(s.client.try_charge(&999), Err(Ok(Error::NotFound)));
    assert_eq!(s.client.try_cancel(&999), Err(Ok(Error::NotFound)));
}
