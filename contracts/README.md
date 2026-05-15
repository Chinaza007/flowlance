# Flowlance Soroban Contracts

Rust smart contracts for recurring payments, split billing, and payment links on Stellar Soroban.

## Prerequisites

- [Rust](https://rustup.rs/) 1.75 or newer (1.89+ recommended for Soroban SDK 25)
- On Windows: [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with the **Desktop development with C++** workload (required for the MSVC linker)
- `wasm32-unknown-unknown` target:

```bash
rustup target add wasm32-unknown-unknown
```

- [Stellar CLI](https://developers.stellar.org/docs/tools/stellar-cli) for deployment

## Workspace layout

```
contracts/
├── Cargo.toml          # workspace root
├── recurring/          # subscription & scheduled transfers
├── split/              # multi-recipient atomic splits
└── payment-link/     # shareable payment link metadata
```

## Build

From the repository root:

```bash
make build
```

Or from this directory:

```bash
cargo build --target wasm32-unknown-unknown --release
```

WASM artifacts:

| Contract      | Path |
|---------------|------|
| `recurring`   | `target/wasm32-unknown-unknown/release/recurring.wasm` |
| `split`       | `target/wasm32-unknown-unknown/release/split.wasm` |
| `payment-link`| `target/wasm32-unknown-unknown/release/payment_link.wasm` |

## Test

```bash
make test
# or
cargo test
```

## Deploy to Stellar Testnet

Build release WASM first, then deploy each contract (replace `YOUR_SECRET_KEY` with a funded testnet key):

```bash
# RecurringPayment
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/recurring.wasm \
  --network testnet \
  --source YOUR_SECRET_KEY

# SplitPayment
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/split.wasm \
  --network testnet \
  --source YOUR_SECRET_KEY

# PaymentLink
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/payment_link.wasm \
  --network testnet \
  --source YOUR_SECRET_KEY
```

Record each returned contract ID for SDK and dashboard configuration.

## CI

```bash
cd contracts && cargo test && cargo build --target wasm32-unknown-unknown --release
```
