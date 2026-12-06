# MedicFund Soroban Testnet Deployment

The registry contract was built on a GitHub-hosted Linux runner, deployed to Stellar Testnet, and initialized with the configured deployer address as admin.

| Item | Value |
| --- | --- |
| Network | Stellar Testnet |
| Contract ID | `CCJFO5SBPLF56YKFDWWVWCQVW4TP5TV7KBTCEEDJ3CBTTOWSZVTTSZGF` |
| Wasm hash | `17a09ab91271391761335ee4dbcf0bc28fee8fbea446da48fdb957f2f538c12f` |
| Wasm upload transaction | [8ce065def2c7b6886fae3d07d8a0ba5de01f2e2fe3360ad4d30d6e7cdd3d520b](https://stellar.expert/explorer/testnet/tx/8ce065def2c7b6886fae3d07d8a0ba5de01f2e2fe3360ad4d30d6e7cdd3d520b) |
| Contract deployment transaction | [88dbbd8f822bbc794c1c0c7241f582b248948742db7e382d7c18ea10989d50b2](https://stellar.expert/explorer/testnet/tx/88dbbd8f822bbc794c1c0c7241f582b248948742db7e382d7c18ea10989d50b2) |
| Initialization transaction | [45815999c9d3b22c2f35aa9255347e1f02fb0fa5807f9d82f882f4dec8c515ed](https://stellar.expert/explorer/testnet/tx/45815999c9d3b22c2f35aa9255347e1f02fb0fa5807f9d82f882f4dec8c515ed) |

## Scope and limitations

- This is a Testnet deployment for development and review, not a production deployment.
- The contract records public payment metadata; it does not hold or transfer funds.
- The frontend and backend do not currently invoke this registry. The backend verifies payments separately through Horizon and keeps requests in memory.
- `record_receipt` requires authorization from both the configured admin and the payer. A backend-only transaction cannot satisfy the payer authorization, so the current receipt flow needs a deliberate redesign before app integration.
- The contract does not verify a Stellar payment itself. Any receipt is an admin attestation, not independent proof of settlement.
- Never store medical identities, diagnoses, documents, or deployer secrets on chain or in the repository.
