# Flowlance contracts

Amounts are in the token's smallest unit (USDC on Stellar has 7 decimals, so 1 USDC is `10_000_000`). Times are Unix timestamps in seconds.

## `recurring`

| Function | Who signs | Description |
| --- | --- | --- |
| `create(subscriber, recipient, token, amount, interval, start_date) -> id` | subscriber | Start a subscription. A past `start_date` means now. |
| `charge(id)` | no one | Collect a due payment. Needs a token allowance from the subscriber to this contract. |
| `cancel(id)` | subscriber | Stop the subscription. |
| `get(id)` | no one | Read a subscription. |
| `is_due(id)` | no one | Whether `charge` can be called now. |

## `split`

| Function | Who signs | Description |
| --- | --- | --- |
| `create(creator, recipients, mode) -> id` | creator | Register a plan for 1 to 20 recipients. |
| `execute(id, token, total_amount)` | creator | Pay all recipients from the creator's balance. Works once per plan. |
| `get(id)` | no one | Read a plan. |

In `Percentage` mode, shares are basis points that add up to 10,000, and the last recipient gets any rounding remainder. In `Fixed` mode, shares are amounts, and `total_amount` must equal their sum.

## `payment-link`

| Function | Who signs | Description |
| --- | --- | --- |
| `create(creator, recipient, token, amount, memo, expires_at) -> id` | creator | Create a link. `expires_at` of `0` means it never expires. Memos are up to 128 bytes. |
| `pay(payer, id)` | payer | Pay the link and close it. |
| `cancel(id)` | creator | Close an unpaid link. |
| `get(id)` | no one | Read a link and its current status. |

## Deploy to testnet

You need the [Stellar CLI](https://developers.stellar.org/docs/tools/cli). From the repository root:

```bash
bash scripts/deploy-testnet.sh
```

This creates and funds a testnet identity called `flowlance-testnet` if you don't have one, deploys all three contracts, and writes their IDs to `.env`. To use an identity you already have, pass its name as an argument.
