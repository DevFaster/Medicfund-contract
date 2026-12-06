# Medicarcontract

Soroban registry contract for opaque MedicFund payment references and receipt attestations. It stores only payment metadata and wallet addresses; it must never store patient identities, diagnoses, or medical documents.

## Security model

The contract is a registry and receipt record, not an escrow contract. The payer's transfer settles directly on Stellar. A backend verifier must first confirm the transaction on Horizon; an authorized registry admin then records a receipt. The on-chain receipt is an admin attestation, not independent proof that the transfer happened. A production design should make this trust boundary explicit or redesign the contract to verify/execute the payment atomically.

## Build and test

Install Rust, the `wasm32v1-none` target, and Stellar CLI/Soroban tooling. Then run:

```sh
cargo build --target wasm32v1-none --release -p medicfund-registry
```

## Deploy

Deployment instructions will be added after test coverage and security review. Never add a deployer secret key to the repository or web app. Start on Stellar Testnet only.

## License

MIT.
