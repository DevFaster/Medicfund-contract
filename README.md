# MedicFund Soroban Registry

This repository contains the standalone Rust/Soroban contract for registering MedicFund provider payment requests and recording verifier-attested receipts. The contract stores public payment metadata and wallet addresses. It does not custody, transfer, or independently verify funds.

> **Status: Testnet prototype.** The current contract is deployed to Stellar Testnet for development and review. It has not received an independent security audit and is not ready for production funds or sensitive data.

## Contract behavior

| Entry point | Authorization | Behavior |
| --- | --- | --- |
| `initialize(admin)` | Admin address | Set the registry administrator once. |
| `authorize_provider(provider)` | Configured admin | Add a provider wallet to the allowlist. |
| `create_request(provider, reference, asset, amount, due_ledger)` | Provider wallet | Store a public request if the provider is allowlisted. |
| `record_receipt(admin, reference, payer)` | Configured admin and payer | Mark an existing, unexpired request as paid and store a receipt. |
| `get_request(reference)` | None | Read a request record. |
| `get_receipt(reference)` | None | Read a receipt record. |

`record_receipt` does not inspect Horizon or prove that a payment happened. The backend currently verifies classic Stellar payments through Horizon, while the application only reads the deployed registry. The app does not yet submit request creation or receipt transactions to this contract. Its on-chain read integration is not a full write integration.

## Security and privacy model

- All contract state is public. Do not store patient identities, diagnoses, medical records, or private billing details.
- Funds move directly between Stellar accounts; the contract is not escrow.
- Only allowlisted providers can create requests.
- Recording a receipt requires both the registry admin and payer authorization.
- An admin-recorded receipt is an attestation and depends on the verifier's correctness.
- The app/backend integration is still being developed; do not rely on this deployment for real payments.

## Requirements

- Rust toolchain.
- Stellar CLI and Soroban-compatible target `wasm32v1-none` for local builds.
- For Windows developers without the MSVC C++ linker, use the repository's Linux GitHub Actions workflow to build the Wasm artifact or build in WSL with the required Rust target.

## Build

From this repository root:

```sh
cargo build --target wasm32v1-none --release -p medicfund-registry
```

The crate includes Soroban tests for the authorized request-to-receipt lifecycle, unlisted providers, duplicate references, invalid request fields, expired requests, and repeated receipts. GitHub Actions runs formatting and the contract test suite on relevant pushes and pull requests. These tests do not replace a security review or a storage-lifecycle review.

Run the same checks locally with `cargo fmt --all -- --check` and `cargo test --workspace`. On Windows these commands need the MSVC C++ linker from Visual Studio Build Tools; the Linux workflow provides a ready CI environment if the linker is unavailable.

The GitHub Actions workflow in `.github/workflows/build-contract.yml` builds the Wasm artifact on Linux and publishes the artifact to the `contract-artifact` branch. This is a build workflow; deployment still requires an authorized wallet and a deliberate network selection.

## Current Testnet deployment

| Item | Value |
| --- | --- |
| Network | Stellar Testnet |
| Contract ID | [`CCJFO5SBPLF56YKFDWWVWCQVW4TP5TV7KBTCEEDJ3CBTTOWSZVTTSZGF`](https://stellar.expert/explorer/testnet/contract/CCJFO5SBPLF56YKFDWWVWCQVW4TP5TV7KBTCEEDJ3CBTTOWSZVTTSZGF) |
| Wasm hash | `17a09ab91271391761335ee4dbcf0bc28fee8fbea446da48fdb957f2f538c12f` |

See [deployment record and transaction links](docs/testnet-deployment.md) for deployment and initialization transactions.

The deployed application uses the [MedicFund web app](https://medicfund.vercel.app) and [backend API](https://medicfund-backend.onrender.com). Both are Testnet prototype services; the backend currently reads this registry but does not write to it.

## Repository structure

```text
contracts/medicfund-registry/   Contract source and crate manifest
.github/workflows/             Linux Wasm build workflow
docs/                          Implementation and deployment records
Cargo.toml                     This repository's Rust workspace manifest
Cargo.lock                     Reproducible Rust dependency lockfile
```

This repository owns its Rust workspace and dependencies. It does not rely on either JavaScript repository's `package.json`.

## Project documents

- [Contract implementation plan](docs/implementation-plan.md)
- [Contract API reference](docs/contract-api.md)
- [Contract test strategy](docs/test-strategy.md)
- [Proposed contributor issue backlog](docs/contributor-issue-backlog.md)
- [Testnet deployment record](docs/testnet-deployment.md)
- [Security reporting](SECURITY.md)
- [Frontend](https://github.com/DevFaster/Medicfund-frontend)
- [Backend API](https://github.com/DevFaster/Medicfund-backend)
- [Contribution guide](CONTRIBUTING.md)

## License

MIT. See [LICENSE](LICENSE).
