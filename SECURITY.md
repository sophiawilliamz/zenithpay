# Security Policy

We take the security of FlowEscrow seriously. If you believe you have found a security vulnerability in our contracts or tools, please report it to us immediately via the process outlined below.

## Supported Versions

Only the latest release of FlowEscrow is supported for security updates.

| Version | Supported |
| ------- | --------- |
| v0.1.x  | :white_check_mark: |

## Reporting a Vulnerability

**Please do not report security vulnerabilities via public GitHub issues.**

Instead, please send all vulnerability reports to: **security@flowescrow.example**

In your report, please include:
- A detailed description of the vulnerability.
- A proof of concept (PoC) or step-by-step instructions to reproduce the issue.
- The potential impact of the vulnerability.

We will acknowledge receipt of your report within 48 hours and work with you to resolve the issue as quickly as possible. Once resolved, we will publish a security advisory and credit you for your discovery.

## Security Practices in FlowEscrow

Our contracts employ strict security design patterns:
1. **Explicit Authentication**: Every state-changing entrypoint verifies the caller's identity via `require_auth()`.
2. **Reentrancy Protection**: Safe state mutation updates happen before external token transfers.
3. **Safe Math**: All calculations use Rust's standard arithmetic checks with compiler overflow checks enabled in Cargo release profiles.
4. **Escrow Separation**: Funds for each stream are locked under the contract's own address and are only withdrawable by the designated employee or refunded to the employer on cancellation.
