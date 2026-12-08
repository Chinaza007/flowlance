#!/usr/bin/env bash
# Build all contracts, deploy them to Stellar testnet, and write their IDs to .env.
# Usage: scripts/deploy-testnet.sh [stellar-cli-identity]   (default: flowlance-testnet)
set -euo pipefail
cd "$(dirname "$0")/.."

identity="${1:-flowlance-testnet}"

if [ -e .env ]; then
  echo ".env already exists; move it away before deploying again." >&2
  exit 1
fi

if ! stellar keys address "$identity" >/dev/null 2>&1; then
  echo "Creating and funding testnet identity '$identity'..."
  stellar keys generate "$identity" --network testnet --fund
fi

(cd contracts && cargo build --locked --target wasm32v1-none --release)

deploy() {
  stellar contract deploy \
    --wasm "contracts/target/wasm32v1-none/release/$1.wasm" \
    --source "$identity" \
    --network testnet
}

recurring="$(deploy recurring)"
split="$(deploy split)"
payment_link="$(deploy payment_link)"

cat > .env <<ENV
STELLAR_NETWORK=testnet
RECURRING_CONTRACT_ID=$recurring
SPLIT_CONTRACT_ID=$split
PAYMENT_LINK_CONTRACT_ID=$payment_link
ENV

cat .env
