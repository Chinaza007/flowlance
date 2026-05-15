.PHONY: build test clean

CONTRACTS_DIR := contracts
TARGET := wasm32-unknown-unknown
PROFILE := release

build:
	cd $(CONTRACTS_DIR) && cargo build --target $(TARGET) --$(PROFILE)

test:
	cd $(CONTRACTS_DIR) && cargo test

clean:
	cd $(CONTRACTS_DIR) && cargo clean
