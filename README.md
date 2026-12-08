# Flowlance

[![Contracts](https://github.com/flowlancenaija/flowlance/actions/workflows/contracts.yml/badge.svg)](https://github.com/flowlancenaija/flowlance/actions/workflows/contracts.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Open-source payment contracts for [Stellar](https://stellar.org): subscriptions, split payments, and payment links that apps can use instead of writing and securing their own.

| Contract | What it does |
| --- | --- |
| [`recurring`](contracts/recurring) | A subscriber approves a token allowance once; each payment can then be collected when it falls due. |
| [`split`](contracts/split) | Pays up to 20 recipients by percentage or fixed amount. Either everyone is paid or no one is. |
| [`payment-link`](contracts/payment-link) | A one-time payment request with an amount, memo, and optional expiry. |

They work with any Stellar token contract, including USDC.

> **Status:** early development. The contracts, [TypeScript SDK](sdk) and [dashboard](dashboard) work on testnet, but are **unaudited**, so don't use them with real funds. The dashboard covers payment links so far.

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

## Who it's for

- **Freelance platforms:** send a client a payment link and split what they earned across a team.
- **Subscription apps:** bill monthly without taking custody of customer funds.
- **Payroll and grants:** pay a whole group in one transaction.

## How recurring payments work

Contracts can't wake themselves up, so someone has to submit a transaction when a payment is due:

1. The subscriber calls `approve` on the token. This allowance caps the total that can be collected.
2. The subscriber calls `create` with the recipient, amount, and interval.
3. Anyone, usually the recipient's backend, calls `charge` once a payment is due. The caller can't change the amount, the recipient, or the schedule.

Missed periods are skipped, not billed later. The subscriber can `cancel` at any time.

## Live on testnet

| Contract | ID |
| --- | --- |
| `recurring` | [`CA5ZXVCV5TBP32YJEHNH6WIMAOZAA6S6IMTAAPKWUDWKQZAWQQMAYUPE`](https://stellar.expert/explorer/testnet/contract/CA5ZXVCV5TBP32YJEHNH6WIMAOZAA6S6IMTAAPKWUDWKQZAWQQMAYUPE) |
| `split` | [`CDX2GC4YJG6KZWJNUTXA6FDFADXJ6IGSX7IXZOCCF6OGAQPFQ4JTUDTQ`](https://stellar.expert/explorer/testnet/contract/CDX2GC4YJG6KZWJNUTXA6FDFADXJ6IGSX7IXZOCCF6OGAQPFQ4JTUDTQ) |
| `payment-link` | [`CB3F372SVXJW2CPD7R2ED3KK5YETFO4LHJF3KB7OHUHUN2K7HVU36FVJ`](https://stellar.expert/explorer/testnet/contract/CB3F372SVXJW2CPD7R2ED3KK5YETFO4LHJF3KB7OHUHUN2K7HVU36FVJ) |

The [SDK guide](sdk/README.md) shows how to use them from TypeScript. To try payment links in your browser, run the [dashboard](dashboard/README.md).

## Build the contracts

You need [Rust](https://rustup.rs/) 1.84 or newer.

```bash
git clone https://github.com/flowlancenaija/flowlance.git
cd flowlance/contracts
rustup target add wasm32v1-none
cargo test
cargo build --target wasm32v1-none --release
```

To deploy to testnet or see each contract's functions, read the [contracts guide](contracts/README.md).

## Roadmap

- [x] `recurring`, `split`, and `payment-link` contracts
- [x] Testnet deployment
- [x] TypeScript SDK
- [ ] Publish the SDK to npm
- [x] Dashboard: payment links
- [ ] Dashboard: subscriptions and splits
- [ ] Security audit, then mainnet

## Contributing

Contributions are welcome: see [CONTRIBUTING.md](CONTRIBUTING.md) and the [open issues](https://github.com/flowlancenaija/flowlance/issues).

## License

[MIT](LICENSE)
