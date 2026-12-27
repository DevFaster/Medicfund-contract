# Contributing to MedicFund Contract

Thanks for helping improve the MedicFund Soroban registry. Contract changes can affect public state and authorization, so explain their security and migration impact.

## Local setup

1. Install Rust and the Stellar CLI.
2. Add the `wasm32v1-none` Rust target.
3. From the repository root, run `cargo fmt --all -- --check` and `cargo test --workspace`, then build with `cargo build --target wasm32v1-none --release -p medicfund-registry`.

## Before opening a pull request

- Run `cargo fmt --all -- --check`, `cargo test --workspace`, and the contract build; report results and toolchain versions.
- Document changes to authorization, state transitions, storage keys, expiration, asset representation, and deployment implications.
- Include or update contract tests for behavior changes as test coverage is added.
- Never deploy to Mainnet as part of a pull request.

## Security and privacy boundaries

- All contract data is public. Do not add patient identities, diagnoses, records, or private billing information.
- `record_receipt` is an admin attestation; the contract does not verify the underlying Stellar payment.
- Do not change admin/provider/payer authorization without explicit security rationale and review.
- The Testnet deployment has not received an independent security audit and is not for production funds.
