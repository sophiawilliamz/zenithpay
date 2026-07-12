# Contributing to FlowEscrow

Thank you for your interest in contributing to FlowEscrow! We welcome contributions from the community to help make decentralized salary streaming on Stellar better, faster, and more secure.

As an open-source project, we hold our code quality, safety, and documentation to high standards. Please read through this guide before you start.

## Development Setup

### Prerequisites

To build and test FlowEscrow smart contracts locally, you will need:
- **Rust**: The latest stable version.
- **Stellar CLI**: Installed and configured.
- **wasm32-unknown-unknown target**: Run `rustup target add wasm32-unknown-unknown`.

Alternatively, you can run and test everything inside Docker without local installations.

### Building Contracts

To build the contracts locally:
```bash
make build
# or: stellar contract build
```

### Running Tests

To run the unit and integration tests:
```bash
make test
# or: cargo test
```

### Formatting & Linting

All contributions must pass code format checks and clippy lints:
```bash
make fmt
make lint
```

## Developing with Docker

If you do not want to install Rust or Stellar CLI locally, you can use the Docker Compose environment:

- **Run tests inside Docker**:
  ```bash
  docker compose run --rm test
  ```
- **Build contracts inside Docker**:
  ```bash
  docker compose run --rm build stellar contract build
  ```

## Pull Request Process

1. **Fork the Repository**: Create a personal fork of this repository.
2. **Create a Feature Branch**: Work on a descriptive branch name (e.g., `feature/add-stream-metadata`).
3. **Write Tests**: Ensure all new features or bug fixes are covered by tests.
4. **Fmt & Lint**: Run `make fmt-check` and `make lint` locally to check for issues.
5. **Submit a PR**: Open a pull request against the `main` branch. Provide a clear description of the changes and link any related issues.

## Code of Conduct

We are committed to providing a welcoming, inclusive, and harassment-free experience for everyone. Please respect other community members and collaborate in good faith.

## License

By contributing to FlowEscrow, you agree that your contributions will be licensed under the project's Apache 2.0 License.
