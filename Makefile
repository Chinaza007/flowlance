.PHONY: build test check deploy-testnet clean

CARGO := cd contracts && cargo

build:
	$(CARGO) build --locked --target wasm32v1-none --release

test:
	$(CARGO) test --locked

# Everything CI runs.
check:
	$(CARGO) fmt --all --check
	$(CARGO) clippy --locked --all-targets -- -D warnings
	$(MAKE) test
	$(MAKE) build

deploy-testnet:
	bash scripts/deploy-testnet.sh

clean:
	$(CARGO) clean
