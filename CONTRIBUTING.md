# Contributing to ZenithPay

Thank you for your interest in contributing to ZenithPay! We welcome contributions to help make decentralized payment processing on Stellar secure and efficient.

## Setup

To run tests and compile locally, you need Rust, the WASM targets, and the Stellar CLI:
```bash
rustup target add wasm32-unknown-unknown
rustup target add wasm32v1-none
```

Alternatively, run in Docker:
```bash
docker compose run --rm test
```

## Workflows
- **Build**: `make build` or `stellar contract build`
- **Test**: `make test` or `cargo test`
- **Lint**: `make lint` or `cargo clippy --all-targets -- -D warnings`
- **Format**: `make fmt` or `cargo fmt --all`
