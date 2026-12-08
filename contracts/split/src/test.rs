use super::*;
use soroban_sdk::testutils::{Address as _, MockAuth, MockAuthInvoke};
use soroban_sdk::IntoVal;

struct Setup {
    env: Env,
    client: SplitContractClient<'static>,
    token: token::Client<'static>,
    creator: Address,
}

/// Creator holds 10_000 tokens.
fn setup() -> Setup {
    let env = Env::default();
    env.mock_all_auths();

    let client = SplitContractClient::new(&env, &env.register(SplitContract, ()));
    let admin = Address::generate(&env);
    let token_id = env.register_stellar_asset_contract_v2(admin).address();
    let token = token::Client::new(&env, &token_id);
    let creator = Address::generate(&env);
    token::StellarAssetClient::new(&env, &token_id).mint(&creator, &10_000);

    Setup {
        env,
        client,
        token,
        creator,
    }
}

impl Setup {
    fn recipients(&self, shares: &[i128]) -> Vec<Recipient> {
        let mut v = Vec::new(&self.env);
        for share in shares {
            v.push_back(Recipient {
                address: Address::generate(&self.env),
                share: *share,
            });
        }
        v
    }

    fn create(&self, recipients: &Vec<Recipient>, mode: SplitMode) -> u64 {
        self.client.create(&self.creator, recipients, &mode)
    }

    fn assert_balances(&self, recipients: &Vec<Recipient>, expected: &[i128]) {
        for (r, e) in recipients.iter().zip(expected) {
            assert_eq!(self.token.balance(&r.address), *e);
        }
    }
}

#[test]
fn create_stores_plan() {
    let s = setup();
    let recipients = s.recipients(&[6_000, 4_000]);
    let id = s.create(&recipients, SplitMode::Percentage);
    let plan = s.client.get(&id);
    assert_eq!(id, 1);
    assert_eq!(plan.creator, s.creator);
    assert_eq!(plan.recipients, recipients);
    assert!(!plan.executed);
}

#[test]
fn create_rejects_bad_recipients() {
    let s = setup();
    let try_create = |shares: &[i128], mode: SplitMode| {
        s.client
            .try_create(&s.creator, &s.recipients(shares), &mode)
    };
    let pct = SplitMode::Percentage;
    let fixed = SplitMode::Fixed;
    assert_eq!(try_create(&[], pct), Err(Ok(Error::EmptyRecipients)));
    assert_eq!(try_create(&[5_000], pct), Err(Ok(Error::InvalidTotal)));
    assert_eq!(try_create(&[10_000, 0], pct), Err(Ok(Error::InvalidShare)));
    assert_eq!(try_create(&[10_001, -1], pct), Err(Ok(Error::InvalidShare)));
    assert_eq!(
        try_create(&[i128::MAX, 1], fixed),
        Err(Ok(Error::InvalidTotal))
    );
    assert_eq!(
        try_create(&[1; 21], fixed),
        Err(Ok(Error::TooManyRecipients))
    );
}

#[test]
fn execute_percentage_split() {
    let s = setup();
    let recipients = s.recipients(&[6_000, 4_000]);
    let id = s.create(&recipients, SplitMode::Percentage);

    s.client.execute(&id, &s.token.address, &1_000);
    s.assert_balances(&recipients, &[600, 400]);
    assert_eq!(s.token.balance(&s.creator), 9_000);
    assert!(s.client.get(&id).executed);
}

#[test]
fn execute_fixed_split() {
    let s = setup();
    let recipients = s.recipients(&[300, 700]);
    let id = s.create(&recipients, SplitMode::Fixed);

    assert_eq!(
        s.client.try_execute(&id, &s.token.address, &1_001),
        Err(Ok(Error::InvalidTotal))
    );
    s.client.execute(&id, &s.token.address, &1_000);
    s.assert_balances(&recipients, &[300, 700]);
}

#[test]
fn rounding_remainder_goes_to_last_recipient() {
    let s = setup();
    let recipients = s.recipients(&[3_333, 3_333, 3_334]);
    let id = s.create(&recipients, SplitMode::Percentage);
    s.client.execute(&id, &s.token.address, &100);
    s.assert_balances(&recipients, &[33, 33, 34]);
}

#[test]
fn execute_max_recipients() {
    let s = setup();
    let recipients = s.recipients(&[500; MAX_RECIPIENTS as usize]);
    let id = s.create(&recipients, SplitMode::Percentage);
    s.client.execute(&id, &s.token.address, &2_000);
    s.assert_balances(&recipients, &[100; MAX_RECIPIENTS as usize]);
}

#[test]
fn execute_only_once() {
    let s = setup();
    let id = s.create(&s.recipients(&[10_000]), SplitMode::Percentage);
    s.client.execute(&id, &s.token.address, &1_000);
    assert_eq!(
        s.client.try_execute(&id, &s.token.address, &1_000),
        Err(Ok(Error::AlreadyExecuted))
    );
}

#[test]
fn execute_rejects_bad_amounts() {
    let s = setup();
    let id = s.create(&s.recipients(&[5_000, 5_000]), SplitMode::Percentage);
    for amount in [0, -1, i128::MAX] {
        assert_eq!(
            s.client.try_execute(&id, &s.token.address, &amount),
            Err(Ok(Error::InvalidAmount))
        );
    }
}

#[test]
fn failed_transfer_reverts_everything() {
    let s = setup();
    let recipients = s.recipients(&[6_000, 4_000]);
    let id = s.create(&recipients, SplitMode::Percentage);

    // The first transfer (9_000) is affordable, the second (6_000) is not.
    let result = s.client.try_execute(&id, &s.token.address, &15_000);
    assert!(result.is_err());
    s.assert_balances(&recipients, &[0, 0]);
    assert!(!s.client.get(&id).executed);
}

#[test]
fn only_creator_can_execute() {
    let s = setup();
    let id = s.create(&s.recipients(&[10_000]), SplitMode::Percentage);
    let impostor = Address::generate(&s.env);

    s.env.mock_auths(&[MockAuth {
        address: &impostor,
        invoke: &MockAuthInvoke {
            contract: &s.client.address,
            fn_name: "execute",
            args: (id, s.token.address.clone(), 1i128).into_val(&s.env),
            sub_invokes: &[],
        },
    }]);
    assert!(s.client.try_execute(&id, &s.token.address, &1).is_err());
    assert!(!s.client.get(&id).executed);
}

#[test]
fn unknown_split() {
    let s = setup();
    assert_eq!(s.client.try_get(&999), Err(Ok(Error::NotFound)));
    assert_eq!(
        s.client.try_execute(&999, &s.token.address, &1),
        Err(Ok(Error::NotFound))
    );
}
