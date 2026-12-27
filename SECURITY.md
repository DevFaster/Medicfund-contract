# Security Policy

The MedicFund Soroban registry is a Testnet prototype and has not received an independent security audit. Do not rely on it for production funds or sensitive data.

## Reporting a vulnerability

Please do not publish exploitable vulnerabilities in a public issue. Use GitHub's private vulnerability reporting for this repository if enabled. Otherwise, contact the repository maintainer privately through GitHub and include reproduction steps, affected commit, and impact. Never include patient data, private keys, or real credentials in a report.

## Supported versions

Only the current `main` branch is considered for security fixes while this project remains a prototype.

## Security boundaries

- Contract storage and events are public; never place health data on-chain.
- `record_receipt` is an admin attestation and does not itself verify a payment.
- Authorization, storage, expiry, upgrade, and network changes should receive careful review.
- The provider allowlist is stored as an instance vector and grows with each provider; review a per-address storage design before large-scale use.
- Do not deploy contract changes to Mainnet without independent security review and explicit product approval.
