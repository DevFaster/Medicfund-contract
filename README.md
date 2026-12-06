# Medicarcontract

Soroban registry contract for opaque MedicFund payment references and receipt attestations. It stores only payment metadata and wallet addresses; it must never store patient identities, diagnoses, or medical documents.

## Security model

The contract is a registry and receipt record, not an escrow contract. The payer's transfer settles directly on Stellar. A backend verifier must first confirm the transaction on Horizon; an authorized registry admin then records a receipt. The on-chain receipt is an admin attestation, not independent proof that the transfer happened. A production design should make this trust boundary explicit or redesign the contract to verify/execute the payment atomically.

## Build and test

Install Rust and the `wasm32v1-none` target. Build locally with:

```sh
cargo build --target wasm32v1-none --release -p medicfund-registry
```

The GitHub Actions workflow also builds the Wasm on Linux and publishes it to the `contract-artifact` branch.

## Deploy

The current test deployment and its transaction links are recorded in [Testnet deployment](docs/testnet-deployment.md). This contract is not production ready. Never add a deployer secret key to the repository or web app.

## License

MIT.
