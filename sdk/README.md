# Flowlance SDK

TypeScript client for the [Flowlance contracts](../contracts/README.md). It connects to the testnet deployment and works in Node.js 22.12 or newer.

It isn't on npm yet, so build it from source:

```bash
cd sdk
npm ci
```

## Connect

```typescript
import { Keypair } from "@stellar/stellar-sdk";
import { FlowlanceClient, parseAmount } from "@flowlance/sdk";

const keypair = Keypair.fromSecret(process.env.STELLAR_SECRET_KEY!);

const flowlance = new FlowlanceClient({
  network: "testnet",
  publicKey: keypair.publicKey(),
  signTransaction: keypair, // or a wallet's signTransaction function
});
```

Amounts are `bigint`s in the token's smallest unit. `parseAmount("12.5")` and `formatAmount(125_000_000n)` convert them, assuming 7 decimals unless you pass another number. `token` is always a token contract ID.

## Payment links

```typescript
const { id } = await flowlance.paymentLink.create({
  token,
  amount: parseAmount("250"),
  memo: "Invoice #1042",
  expiresAt: new Date("2027-06-01"),
});

// Later, connected as the payer:
await flowlance.paymentLink.pay(id);
```

Anyone can create a link, with any token contract. A malicious token could try to use the payer's signature to take their other tokens, so `pay` checks what would be signed and throws `UnsafePayment` if it's more than the payment itself. If you call the contract without this SDK, make the same check. Before asking someone to pay, also check that `token` is one you recognize, because anyone can make a token called "USDC".

## Split payments

```typescript
const { id } = await flowlance.split.create({
  mode: "percentage",
  recipients: [
    { address: alice, percent: 60 },
    { address: bob, percent: 40 },
  ],
});

await flowlance.split.execute(id, { token, totalAmount: parseAmount("1000") });
```

For exact amounts, use `mode: "fixed"` and give each recipient an `amount`.

## Recurring payments

```typescript
// Allow up to 600 in total to be collected over the next 180 days...
await flowlance.recurring.approve({ token, amount: parseAmount("600"), expiresInDays: 180 });

// ...in payments of 50, every 30 days.
const { id } = await flowlance.recurring.create({
  recipient,
  token,
  amount: parseAmount("50"),
  interval: "monthly",
});

// Later, from any account:
if (await flowlance.recurring.isDue(id)) {
  await flowlance.recurring.charge(id);
}
```

An account has one allowance per token, shared by all its subscriptions in that token. Calling `approve` again replaces it.

## Methods

| | |
| --- | --- |
| `recurring` | `approve`, `allowance`, `create`, `charge`, `cancel`, `get`, `isDue` |
| `split` | `create`, `execute`, `get` |
| `paymentLink` | `create`, `pay`, `cancel`, `get` |

Methods that send a transaction wait for it to be confirmed and return its `hash`.

## Errors

When a contract rejects a call, you get a `FlowlanceError`. Its `code` is the contract's error name, such as `NotDue`, or `TokenError` if the token refused the transfer.

```typescript
try {
  await flowlance.recurring.charge(id);
} catch (error) {
  if (error instanceof FlowlanceError && error.code === "NotDue") return;
  throw error;
}
```

## Development

```bash
npm run typecheck
npm test
npm run test:testnet  # makes real testnet payments; takes about two minutes
```

After changing a contract, run `make build` in the repository root and then `npm run specs` here.
