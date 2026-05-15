# RecurringPayment Contract

Soroban contract for on-chain subscription metadata: recipient, amount, interval, and start date. Off-chain workers or keepers can call `is_due` and initiate USDC transfers when a period elapses.

## Build

```bash
cd contracts
cargo build -p recurring --target wasm32-unknown-unknown --release
```

Output: `target/wasm32-unknown-unknown/release/recurring.wasm`

## Test

```bash
cargo test -p recurring
```

## Deploy (Stellar Testnet)

```bash
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/recurring.wasm \
  --network testnet \
  --source YOUR_SECRET_KEY
```

## Functions

| Function | Description |
|----------|-------------|
| `create` | Register a subscription (subscriber must authorize) |
| `cancel` | Deactivate a subscription |
| `get` | Read subscription state |
| `is_due` | Check if a timestamp is on a payment boundary |
