# Contributing to Flowlance

## Picking up an issue

1. Choose an [open issue](https://github.com/flowlancenaija/flowlance/issues) and comment with how you plan to approach it.
2. Wait until a maintainer assigns it to you before you start.
3. Fork the repo, work on a branch, and open a PR with `Closes #<issue>` in the description.

Found a bug or have an idea? Open an issue first so we can agree on the scope.

## Setup

You need [Rust](https://rustup.rs/) 1.84 or newer, with the Soroban build target:

```bash
rustup target add wasm32v1-none
```

The SDK and dashboard need Node.js 22.12 or newer. On Windows, also install the [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with **Desktop development with C++**.

## Before you open a PR

For contracts, run `make check`. Without `make`, run these from `contracts/`:

```bash
cargo fmt --all --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --target wasm32v1-none --release
```

For the SDK, run these from `sdk/`:

```bash
npm ci
npm run typecheck
npm test
```

For the dashboard, run these from `dashboard/`:

```bash
npm ci --prefix ../sdk
npm ci
npm run typecheck
npm run build
```

- Contract changes need tests, including the failure paths: bad input, wrong signer, wrong state.
- Error codes and event fields are public API. Add new ones; don't renumber or rename existing ones.
- Keep a PR to one issue.
- You must understand and have tested what you submit, whatever tools you used to write it.
