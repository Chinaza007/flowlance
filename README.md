# 🌊 Flowlance

> **Modular payment infrastructure for the Stellar ecosystem** — recurring payments, split billing, and payment links powered by Soroban smart contracts.

[License: MIT](LICENSE)
[Built on Stellar](https://stellar.org)
[Soroban](https://soroban.stellar.org)
[TypeScript](https://typescriptlang.org)
[Rust](https://rustup.rs)

---

## What is Flowlance?

Flowlance is an open-source, developer-first payment toolkit built on **Stellar** and **Soroban**. It gives any application the building blocks to implement:

- 🔁 **Recurring Payments** — on-chain subscriptions and scheduled transfers
- ✂️ **Split Payments** — split bills, salaries, or revenues across multiple wallets
- 🔗 **Payment Links** — shareable, one-click USDC payment requests
- 📊 **Dashboard** — a React/Next.js UI to manage and track all payment flows

Think of it as **Stripe-like payment primitives, but fully decentralized on Stellar**.

---

## Why Flowlance?

The Stellar ecosystem has excellent infrastructure for transfers and asset issuance, but lacks **composable, reusable payment patterns** that developers can drop into their apps. Flowlance fills that gap by providing:

- **Smart contracts** (Rust/Soroban) for the core payment logic
- **A TypeScript SDK** for easy frontend and backend integration
- **An open-source dashboard** so any project can self-host their payment management UI

Whether you're building a freelance platform, a payroll system, a subscription SaaS, or a group expense app — Flowlance gives you the infrastructure layer you need.

---

## Architecture

```
flowlance/
├── contracts/                  # Rust / Soroban smart contracts
│   ├── recurring/              # Subscription & scheduled payment logic
│   ├── split/                  # Multi-recipient payment splitting
│   └── payment-link/           # One-time & reusable payment links
│
├── sdk/                        # TypeScript SDK (npm package)
│   ├── src/
│   │   ├── recurring.ts        # RecurringPayment client
│   │   ├── split.ts            # SplitPayment client
│   │   ├── payment-link.ts     # PaymentLink client
│   │   └── index.ts
│   └── package.json
│
├── dashboard/                  # Next.js frontend
│   ├── app/
│   │   ├── payments/           # Payment history & management
│   │   ├── subscriptions/      # Recurring payment management
│   │   └── links/              # Payment link generator
│   └── package.json
│
└── docs/                       # Documentation
```

---

## Features

### 🔁 Recurring Payments

Create on-chain subscriptions where USDC is automatically transferred on a defined schedule (weekly, monthly, etc.). Built with Soroban smart contracts — no centralized cron job required.

```typescript
import { FlowlanceClient } from '@flowlance/sdk';

const client = new FlowlanceClient({ network: 'testnet' });

const subscription = await client.recurring.create({
  recipient: 'GXXXXXXX...',
  amount: '50',         // 50 USDC
  interval: 'monthly',
  startDate: new Date(),
});
```

### ✂️ Split Payments

Define a list of recipients with percentage or fixed-amount splits. A single transaction distributes funds across all parties atomically.

```typescript
const split = await client.split.create({
  recipients: [
    { address: 'GAAA...', share: 60 },  // 60%
    { address: 'GBBB...', share: 25 },  // 25%
    { address: 'GCCC...', share: 15 },  // 15%
  ],
  totalAmount: '1000',   // 1000 USDC
  memo: 'Q2 Revenue Split',
});
```

### 🔗 Payment Links

Generate a shareable URL (or QR code) that pre-fills a Stellar payment. Perfect for invoices, donations, or checkout flows.

```typescript
const link = await client.paymentLink.create({
  recipient: 'GDDD...',
  amount: '250',
  memo: 'Invoice #1042',
  expiresAt: '2026-06-01',
});

console.log(link.url);  // https://pay.flowlance.xyz/l/abc123
```

---

## Getting Started

### Prerequisites

- [Rust](https://rustup.rs/) (1.75+) with `wasm32-unknown-unknown` target
- [Stellar CLI](https://developers.stellar.org/docs/tools/stellar-cli) (`stellar`)
- Node.js 18+

### 1. Clone the repository

```bash
git clone https://github.com/YOUR_USERNAME/flowlance.git
cd flowlance
```

### 2. Build the smart contracts

```bash
cd contracts
cargo build --target wasm32-unknown-unknown --release
```

### 3. Deploy to Stellar Testnet

```bash
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/recurring.wasm \
  --network testnet \
  --source YOUR_SECRET_KEY
```

### 4. Install the SDK

```bash
cd sdk
npm install
npm run build
```

### 5. Run the dashboard

```bash
cd dashboard
npm install
npm run dev
# Open http://localhost:3000
```

---

## SDK Reference

### `FlowlanceClient`


| Method                        | Description                           |
| ----------------------------- | ------------------------------------- |
| `recurring.create(params)`    | Create a new recurring payment        |
| `recurring.cancel(id)`        | Cancel an active subscription         |
| `recurring.list(address)`     | List all subscriptions for an address |
| `split.create(params)`        | Create a split payment                |
| `split.execute(id)`           | Execute a pending split               |
| `paymentLink.create(params)`  | Generate a payment link               |
| `paymentLink.resolve(linkId)` | Fetch payment link details            |


Full SDK documentation: [docs/sdk.md](docs/sdk.md)

---

## Smart Contracts

All contracts are written in Rust and deployed on Stellar's **Soroban** smart contract platform.


| Contract       | Description                                   | Status        |
| -------------- | --------------------------------------------- | ------------- |
| `recurring`    | Manages subscriptions and scheduled transfers | ✅ Implemented |
| `split`        | Handles multi-recipient atomic splits         | ✅ Implemented |
| `payment-link` | Stores and validates payment link metadata    | ✅ Implemented |


---

## Contributing

Flowlance is part of the **[Stellar Wave Program](https://www.drips.network/wave/stellar)** on Drips — a monthly open-source contribution cycle where contributors **Fix, Merge, and Earn** rewards.

### How to contribute

1. Browse [open issues](https://github.com/YOUR_USERNAME/flowlance/issues) tagged for the current Wave
2. Comment on an issue to apply
3. Fork the repo, create a branch, and submit a PR
4. Earn Points that convert to real USDC rewards 🎉

### Good First Issues

Look for issues tagged `good first issue` — these are scoped, well-documented tasks perfect for new contributors.

### Development Guidelines

- All Soroban contracts must include unit tests
- TypeScript code must pass `tsc` with no errors
- PRs must include a brief description of what was changed and why
- Follow the [Stellar Contribution Guide](https://developers.stellar.org/docs/contribution-guide)

---

## Roadmap

- Project scaffold & repo setup
- `RecurringPayment` Soroban contract
- `SplitPayment` Soroban contract
- `PaymentLink` Soroban contract
- TypeScript SDK v0.1
- Next.js dashboard v0.1
- Stellar Testnet deployment scripts
- SDK npm package publish
- Mainnet deployment
- Audit

---

## Network & Tokens

Flowlance uses **USDC** on the Stellar network as the primary payment token. Testnet deployments use Stellar's Friendbot for funding.


| Network         | Status         |
| --------------- | -------------- |
| Stellar Testnet | ✅ Supported    |
| Stellar Mainnet | 🔜 Coming soon |


---

## License

MIT © [Your Name] — see [LICENSE](LICENSE) for details.

---

## Links

- 🌐 [Stellar Developer Docs](https://developers.stellar.org)
- 🔧 [Soroban Smart Contracts](https://soroban.stellar.org)
- 💧 [Drips Wave Program](https://www.drips.network/wave/stellar)
- 💬 [Discord](https://discord.gg/drips)

