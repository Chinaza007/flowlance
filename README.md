# Flowlance

[![Contracts](https://github.com/Chinaza007/flowlance/actions/workflows/contracts.yml/badge.svg)](https://github.com/Chinaza007/flowlance/actions/workflows/contracts.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

Open-source payment contracts for [Stellar](https://stellar.org): subscriptions, split payments, and payment links that apps can use instead of writing and securing their own.

| Contract | What it does |
| --- | --- |
| [`recurring`](contracts/recurring) | A subscriber approves a token allowance once; each payment can then be collected when it falls due. |
| [`split`](contracts/split) | Pays up to 20 recipients by percentage or fixed amount. Either everyone is paid or no one is. |
| [`payment-link`](contracts/payment-link) | A one-time payment request with an amount, memo, and optional expiry. |

They work with any Stellar token contract, including USDC.

> **Status:** early development. The contracts are tested but **unaudited**, so don't use them with real funds. The TypeScript SDK and dashboard are not built yet.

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

## Quick start

You need [Rust](https://rustup.rs/) 1.84 or newer.

```bash
git clone https://github.com/Chinaza007/flowlance.git
cd flowlance/contracts
rustup target add wasm32v1-none
cargo test
cargo build --target wasm32v1-none --release
```

To deploy to testnet or see each contract's functions, read the [contracts guide](contracts/README.md).

## Roadmap

- [x] `recurring`, `split`, and `payment-link` contracts
- [ ] Testnet deployment ([#10](https://github.com/Chinaza007/flowlance/issues/10))
- [ ] TypeScript SDK ([#5](https://github.com/Chinaza007/flowlance/issues/5), [#6](https://github.com/Chinaza007/flowlance/issues/6), [#7](https://github.com/Chinaza007/flowlance/issues/7), [#8](https://github.com/Chinaza007/flowlance/issues/8))
- [ ] Next.js dashboard ([#9](https://github.com/Chinaza007/flowlance/issues/9))
- [ ] Security audit, then mainnet

## Contributing

Contributions are welcome: see [CONTRIBUTING.md](CONTRIBUTING.md) and the [open issues](https://github.com/Chinaza007/flowlance/issues).

## License

[MIT](LICENSE)
