use super::*;
use soroban_sdk::testutils::{Address as _, Ledger as _, MockAuth, MockAuthInvoke};
use soroban_sdk::IntoVal;

const NOW: u64 = 1_700_000_000;

struct Setup {
    env: Env,
    client: PaymentLinkContractClient<'static>,
    token: token::Client<'static>,
    creator: Address,
    recipient: Address,
    payer: Address,
}

/// Payer holds 1_000 tokens.
fn setup() -> Setup {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().set_timestamp(NOW);

    let client = PaymentLinkContractClient::new(&env, &env.register(PaymentLinkContract, ()));
    let admin = Address::generate(&env);
    let token_id = env.register_stellar_asset_contract_v2(admin).address();
    let token = token::Client::new(&env, &token_id);
    let payer = Address::generate(&env);
    token::StellarAssetClient::new(&env, &token_id).mint(&payer, &1_000);

    Setup {
        creator: Address::generate(&env),
        recipient: Address::generate(&env),
        env,
        client,
        token,
        payer,
    }
}

impl Setup {
    fn create(&self, amount: i128, expires_at: u64) -> u64 {
        self.client.create(
            &self.creator,
            &self.recipient,
            &self.token.address,
            &amount,
            &String::from_str(&self.env, "Invoice #1042"),
            &expires_at,
        )
    }
}

#[test]
fn create_stores_link() {
    let s = setup();
    let id = s.create(250, 0);
    let link = s.client.get(&id);
    assert_eq!(id, 1);
    assert_eq!(link.creator, s.creator);
    assert_eq!(link.recipient, s.recipient);
    assert_eq!(link.amount, 250);
    assert_eq!(link.memo, String::from_str(&s.env, "Invoice #1042"));
    assert_eq!(link.status, LinkStatus::Active);
}

#[test]
fn create_rejects_bad_input() {
    let s = setup();
    let try_create = |amount: i128, memo: &str, expires_at: u64| {
        s.client.try_create(
            &s.creator,
            &s.recipient,
            &s.token.address,
            &amount,
            &String::from_str(&s.env, memo),
            &expires_at,
        )
    };
    let long_memo = core::str::from_utf8(&[b'x'; 129]).unwrap();
    assert_eq!(try_create(0, "", 0), Err(Ok(Error::InvalidAmount)));
    assert_eq!(try_create(1, long_memo, 0), Err(Ok(Error::MemoTooLong)));
    assert_eq!(try_create(1, "", NOW), Err(Ok(Error::InvalidExpiry)));
}

#[test]
fn pay_transfers_and_closes_link() {
    let s = setup();
    let id = s.create(250, 0);
    s.client.pay(&s.payer, &id);

    assert_eq!(s.token.balance(&s.recipient), 250);
    assert_eq!(s.token.balance(&s.payer), 750);
    assert_eq!(s.client.get(&id).status, LinkStatus::Paid);
}

#[test]
fn pay_only_once() {
    let s = setup();
    let id = s.create(250, 0);
    s.client.pay(&s.payer, &id);
    assert_eq!(s.client.try_pay(&s.payer, &id), Err(Ok(Error::AlreadyPaid)));
    assert_eq!(s.token.balance(&s.recipient), 250);
}

#[test]
fn expired_link_cannot_be_paid() {
    let s = setup();
    let id = s.create(250, NOW + 100);

    s.env.ledger().set_timestamp(NOW + 99);
    assert_eq!(s.client.get(&id).status, LinkStatus::Active);

    s.env.ledger().set_timestamp(NOW + 100);
    assert_eq!(s.client.get(&id).status, LinkStatus::Expired);
    assert_eq!(s.client.try_pay(&s.payer, &id), Err(Ok(Error::Expired)));
}

#[test]
fn failed_payment_leaves_link_active() {
    let s = setup();
    let id = s.create(1_001, 0);
    assert!(s.client.try_pay(&s.payer, &id).is_err());
    assert_eq!(s.client.get(&id).status, LinkStatus::Active);
}

#[test]
fn cancelled_link_cannot_be_paid() {
    let s = setup();
    let id = s.create(250, 0);
    s.client.cancel(&id);
    assert_eq!(s.client.get(&id).status, LinkStatus::Cancelled);
    assert_eq!(s.client.try_pay(&s.payer, &id), Err(Ok(Error::Cancelled)));
}

#[test]
fn paid_link_cannot_be_cancelled() {
    let s = setup();
    let id = s.create(250, 0);
    s.client.pay(&s.payer, &id);
    assert_eq!(s.client.try_cancel(&id), Err(Ok(Error::AlreadyPaid)));
}

#[test]
fn only_creator_can_cancel() {
    let s = setup();
    let id = s.create(250, 0);
    s.env.mock_auths(&[MockAuth {
        address: &s.payer,
        invoke: &MockAuthInvoke {
            contract: &s.client.address,
            fn_name: "cancel",
            args: (id,).into_val(&s.env),
            sub_invokes: &[],
        },
    }]);
    assert!(s.client.try_cancel(&id).is_err());
    assert_eq!(s.client.get(&id).status, LinkStatus::Active);
}

#[test]
fn unknown_link() {
    let s = setup();
    assert_eq!(s.client.try_get(&999), Err(Ok(Error::NotFound)));
    assert_eq!(s.client.try_pay(&s.payer, &999), Err(Ok(Error::NotFound)));
}
