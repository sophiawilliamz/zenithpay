# FlowEscrow Contracts

[![CI Status](https://github.com/sophiawilliamz/FlowEscrow/actions/workflows/ci.yml/badge.svg)](https://github.com/sophiawilliamz/FlowEscrow/actions/workflows/ci.yml)
[![License: Apache 2.0](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](LICENSE)

Soroban smart contracts for **FlowEscrow** — decentralized real-time payroll and salary streaming on the Stellar blockchain.

FlowEscrow lets employers stream salaries to employees in real-time, per-second. Instead of waiting for a monthly paycheck, employees earn and can withdraw their salary continuously as they work — fully on-chain, trustless, and transparent.

---

## Why FlowEscrow?

- **Real-time pay** — employees access earned wages any time, not just payday.
- **Trustless escrow** — funds locked on-chain; employer cannot claw back earned salary.
- **Transparent** — every stream, withdrawal, and cancellation is an immutable on-chain event.
- **Stellar-native** — built on Stellar's fast, low-fee infrastructure with Soroban smart contracts.
- **Flexible** — pause, resume, top-up, or cancel streams; optional hard stop time.
- **Multi-token** — each stream can use any SEP-41 compliant token; employer and employee can run concurrent streams in different assets.

---

## Project Structure

```
.
├── .github
│   └── workflows
│       └── ci.yml          # Continuous Integration workflow
├── contracts
│   ├── stream              # Core salary streaming and escrow contract
│   │   ├── src
│   │   │   ├── lib.rs      # Stream entrypoints
│   │   │   ├── storage.rs  # Persistence and claimable calculation
│   │   │   ├── events.rs   # On-chain event publishing
│   │   │   ├── types.rs    # Domain models and storage keys
│   │   │   └── test.rs     # Contract tests
│   │   └── Cargo.toml
│   └── token               # Fungible payment token contract
│       ├── src
│       │   ├── lib.rs      # SEP-41 compliant token implementation
│       │   ├── storage.rs  # Token persistence helper methods
│       │   ├── types.rs    # Token data keys and models
│       │   └── test.rs     # Token contract tests
│       └── Cargo.toml
├── docs
│   └── api-reference.md    # API documentation reference
├── scripts
│   ├── build.sh            # Contract build helper script
│   ├── deploy-local.sh     # Local Soroban deployment script
│   ├── deploy-testnet.sh    # Testnet deployment helper
│   └── init-testnet.sh     # Testnet contract initializer
├── Cargo.toml              # Cargo workspace configuration
├── Makefile                # Command automation Makefile
├── Dockerfile              # Docker development environment
├── docker-compose.yml      # Docker compose configuration
├── CONTRIBUTING.md         # Open-source contributing guidelines
├── SECURITY.md             # Project security policy
└── README.md               # Project documentation (this file)
```

---

## Quick Start

### Prerequisites

To run locally:
- **Rust** (latest stable)
- **Stellar CLI**
- Target: `rustup target add wasm32-unknown-unknown`

Or, build and run tests entirely using **Docker** (see below).

### Local Commands

#### 1. Build Contracts
```bash
make build
# or: stellar contract build
```

#### 2. Run Tests
```bash
make test
# or: cargo test
```

#### 3. Format & Lint
```bash
make fmt-check
make lint
```

---

## Docker (No local Rust or Stellar CLI required)

Build and test entirely inside Docker:

### Run tests:
```bash
docker compose run --rm test
```

### Build contracts only:
```bash
docker compose run --rm build stellar contract build
```

The `cargo-cache` volume persists the Cargo registry between runs so subsequent builds are fast.

---

## Stream Contract Reference

Full parameter, return value, error, and example documentation: [docs/api-reference.md](docs/api-reference.md)

### Core Functions

| Function | Caller | Description |
| -------- | ------ | ----------- |
| `initialize(admin)` | Admin | Set contract admin |
| `create_stream(employer, employee, token, deposit, rate_per_second, stop_time)` | Employer | Create stream, lock deposit |
| `create_streams_batch(employer, params)` | Employer | Create multiple streams atomically; all succeed or all revert |
| `withdraw(employee, stream_id)` | Employee | Withdraw all claimable earnings |
| `top_up(employer, stream_id, amount)` | Employer | Add more funds to active stream |
| `pause_stream(employer, stream_id)` | Employer | Pause accrual |
| `resume_stream(employer, stream_id)` | Employer | Resume accrual |
| `cancel_stream(employer, stream_id)` | Employer | Pay employee earned share, refund remainder |
| `get_stream(stream_id)` | Anyone | Read stream state |
| `claimable(stream_id)` | Anyone | Query withdrawable amount right now |
| `stream_count()` | Anyone | Total streams created |

### Batch vs Individual Stream Creation — Fee Comparison

| Approach | Transactions | Approx. fee |
| -------- | ------------ | ----------- |
| $N$ individual `create_stream` calls | $N$ | $N \times$ base fee |
| One `create_streams_batch` call | 1 | $1 \times$ base fee + per-stream resource overhead |

`create_streams_batch` is cheaper for $N \geq 2$ because Stellar charges one base fee per transaction. Per-stream resource overhead grows linearly but is far smaller than the per-transaction base fee saved.

---

## Stream Status Lifecycle

```
       +--------+
       | Active |<=====================+
       +--------+                      |
        |  |  |                        |
        |  |  +----> (Pause) -----> +--------+
        |  |                        | Paused |
        |  | <------ (Resume) ----- +--------+
        |  |
        |  +-------> (Cancel) ------> +-----------+
        |                             | Cancelled |
        |                             +-----------+
        v
 (Exhausted / Fully Streamed)
        |
        v
  +-----------+
  | Exhausted |
  +-----------+
```

---

## Claimable Calculation

$$claimable = \min((now - last\_withdraw\_time) \times rate\_per\_second, deposit - withdrawn)$$

*Note: Time is capped at `stop_time` if set. Paused time is excluded.*

---

## Deployment

### Testnet
```bash
./scripts/build.sh
./scripts/deploy-testnet.sh

export STELLAR_ADMIN_ADDRESS=<YOUR_PUBLIC_KEY>
export TOKEN_CONTRACT_ID=<FROM_DEPLOY>
export STREAM_CONTRACT_ID=<FROM_DEPLOY>
./scripts/init-testnet.sh
```

### Local
```bash
make deploy-local
```

---

## Technology Stack

- **Blockchain**: Stellar (Soroban)
- **Language**: Rust
- **SDK**: Soroban SDK v22.0.0
- **CI/CD**: GitHub Actions
- **Containerization**: Docker & Docker Compose

---

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## Security

See [SECURITY.md](SECURITY.md). Report vulnerabilities to **security@flowescrow.example** — not via public issues.

## License

FlowEscrow is licensed under the Apache 2.0 License. See [LICENSE](LICENSE) for details.

---
Built with ❤️ on Stellar