# Registry contract API

This reference describes the current Soroban contract source. The deployed Testnet contract ID and transactions are listed in [testnet-deployment.md](testnet-deployment.md).

## Entry points

| Method | Required authorization | Effect |
| --- | --- | --- |
| `initialize(admin)` | `admin` | Sets the administrator once and initializes the provider allowlist. |
| `authorize_provider(provider)` | Stored admin | Adds a provider address to the allowlist. Calling it again for the same address has no effect. |
| `create_request(provider, reference, asset, amount, due_ledger)` | `provider` | Stores a public request for an allowlisted provider. Reference must be non-empty and unique; amount must be positive. |
| `record_receipt(admin, reference, payer)` | Stored admin and `payer` | Marks an existing request paid and stores an attested receipt if the request is not already paid or expired. |
| `get_request(reference)` | None | Returns the request or `None`. |
| `get_receipt(reference)` | None | Returns the receipt or `None`. |

## Data and trust boundaries

- `asset` is an address and `amount` is an integer in the asset’s smallest unit. The contract does not inspect token metadata or transfer tokens.
- `due_ledger` is compared with the current ledger sequence. A receipt can be recorded when the current sequence is equal to the due ledger; it is rejected when the current sequence is greater.
- Request and receipt fields are public on-chain state. References must be opaque and must never identify a patient or reveal medical information.
- `record_receipt` trusts an authorized admin attestation and payer authorization. It does not query Horizon or prove that a payment was settled.
- Contract validation currently uses invocation errors from `panic!`; it does not expose a stable typed error enum.
- The allowlist is currently an instance `Vec<Address>`. Large provider counts need a reviewed storage design before production use.

## Local checks

Run `cargo fmt --all -- --check`, `cargo test --workspace`, and `cargo build --target wasm32v1-none --release -p medicfund-registry`. On Windows, the test and build commands need the MSVC C++ linker; GitHub Actions runs tests and the Wasm build on Linux.
