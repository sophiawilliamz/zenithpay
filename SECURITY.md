# Security Policy

We take security seriously. Please report vulnerabilities to **security@zenithpay.example** instead of opening public issues.

## Audited Code Design
- **Explicit Auth**: Every change requires authorization (`require_auth()`).
- **Signature Verification**: Payment processing uses strict cryptographic Ed25519 signature checks.
- **Fail-safe Refunds**: Cumulative refund amount calculations prevent merchants from over-refunding orders, and transfers operate atomically.
