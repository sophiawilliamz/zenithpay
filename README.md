# ZenithPay Contracts

[![CI Status](https://github.com/sophiawilliamz/FlowEscrow/actions/workflows/ci.yml/badge.svg)](https://github.com/sophiawilliamz/FlowEscrow/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

Decentralized, secure, and highly scalable payment processing smart contracts for Soroban Stellar.

**ZenithPay** is a comprehensive payment processing smart contract for the Stellar Soroban network, featuring merchant management, payment processing with signature validation, refunds, multi-signature payments, and advanced payment history queries (with filtering, sorting, and pagination).

---

## Features

- **Merchant Management**: Secure, authorized merchant registration.
- **Payment Processing**: Multi-token payments featuring off-chain merchant authorization verified on-chain via Ed25519 signatures.
- **Atomic Refunds**: Partial and full refund workflows with a 30-day window limit, preventing over-refunds.
- **Multi-Signature Payments**: Shared account payment requests with custom signatory thresholds.
- **Advanced Querying**: Paginated, filtered, and sorted transaction history queries directly on-chain.
- **Storage Cleanup**: Automated archiving and cleanup of expired payment records.

---

## Project Structure

```
zenithpay-contracts/
├── Contracts/
│   └── payment-processing-contract/
│       ├── Cargo.toml          # Contract manifest
│       └── src/
│           ├── lib.rs          # Main entrypoints & contract impl
│           ├── types.rs        # Structs, enums, & storage keys
│           ├── storage.rs      # Persistent, instance & temporary storage helpers
│           ├── error.rs        # Contract custom error definitions
│           ├── helper.rs       # Validation helpers
│           └── test.rs         # Cryptographic unit & integration tests
├── Cargo.toml                  # Cargo workspace manifest
├── Makefile                    # Task runner
├── Dockerfile                  # Container build config
├── docker-compose.yml          # Container orchestration services
├── CONTRIBUTING.md             # Contribution guide
├── SECURITY.md                 # Security policy
└── README.md                   # Project overview (this file)
```

---

## Quick Start

### Prerequisites
- **Rust** (latest stable version)
- **Stellar CLI** (or run containerized via Docker)
- **WASM targets**: `rustup target add wasm32-unknown-unknown wasm32v1-none`

### Build
```bash
make build
# or: stellar contract build
```

### Test
```bash
make test
# or: cargo test
```

---

## Docker (No local Rust or Stellar CLI required)

Run the test suite inside Docker:
```bash
docker compose run --rm test
```

Build contracts only inside Docker:
```bash
docker compose run --rm build stellar contract build
```

---

## Core Functions API

### Merchant Management
- `register_merchant(merchant_address, name, description, contact_info, category)`
  - Registers a merchant profile. Categorization is flexible (e.g. Retail, Service).

### Payment Processing
- `process_payment_with_signature(payer, order, signature, merchant_public_key)`
  - Processes a payment atomically. Checks that the merchant signed the order hash using the corresponding public key before transferring tokens from the payer to the merchant.

### Refunds
- `initiate_refund(caller, refund_id, order_id, amount, reason)`
  - Initiates a refund request. Allowed within 30 days of payment.
- `approve_refund(caller, refund_id)`
  - Merchant or admin approval.
- `execute_refund(refund_id)`
  - Performs the token transfer back to the payer atomically and updates the original payment status.

### Multi-Signature Payments
- `initiate_multisig_payment(payer, order, signers, threshold)`
  - Opens a multi-party signature transaction.
- `approve_multisig_payment(caller, multisig_id)`
  - Signs/approves the payment.
- `execute_multisig_payment(multisig_id)`
  - Performs the transaction once approvals reach the required threshold.

---

## Payment History Query Features

ZenithPay provides comprehensive querying directly on-chain:

1. **Filtering**:
   - Filter by date range (paid_at timestamp).
   - Filter by amount range (min/max).
   - Filter by token address.
   - Filter by status (`Completed`, `PartiallyRefunded`, `FullyRefunded`, or `Any` to skip status checks).

2. **Sorting**:
   - Sort fields: `Date` or `Amount`.
   - Sort order: `Ascending` or `Descending`.

3. **Pagination**:
   - Cursor-based: uses `order_id` as next cursor.
   - Limit: configurable size (capped at 100).

---

## License

This project is licensed under the MIT License. See [LICENSE](LICENSE) for details.
