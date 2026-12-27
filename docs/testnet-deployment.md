# MedicFund Soroban Testnet Deployment

The registry contract was built on a GitHub-hosted Linux runner, deployed to Stellar Testnet, and initialized with the configured deployer address as admin.

| Item | Value |
| --- | --- |
| Network | Stellar Testnet |
| Contract ID | [`CCJFO5SBPLF56YKFDWWVWCQVW4TP5TV7KBTCEEDJ3CBTTOWSZVTTSZGF`](https://stellar.expert/explorer/testnet/contract/CCJFO5SBPLF56YKFDWWVWCQVW4TP5TV7KBTCEEDJ3CBTTOWSZVTTSZGF) |
| Wasm hash | `17a09ab91271391761335ee4dbcf0bc28fee8fbea446da48fdb957f2f538c12f` |
| Wasm upload transaction | [8ce065def2c7b6886fae3d07d8a0ba5de01f2e2fe3360ad4d30d6e7cdd3d520b](https://stellar.expert/explorer/testnet/tx/8ce065def2c7b6886fae3d07d8a0ba5de01f2e2fe3360ad4d30d6e7cdd3d520b) |
| Contract deployment transaction | [88dbbd8f822bbc794c1c0c7241f582b248948742db7e382d7c18ea10989d50b2](https://stellar.expert/explorer/testnet/tx/88dbbd8f822bbc794c1c0c7241f582b248948742db7e382d7c18ea10989d50b2) |
| Initialization transaction | [45815999c9d3b22c2f35aa9255347e1f02fb0fa5807f9d82f882f4dec8c515ed](https://stellar.expert/explorer/testnet/tx/45815999c9d3b22c2f35aa9255347e1f02fb0fa5807f9d82f882f4dec8c515ed) |

## Application endpoints

- **Web app:** [https://medicfund.vercel.app](https://medicfund.vercel.app)
- **Backend API:** [https://medicfund-backend.onrender.com](https://medicfund-backend.onrender.com)
- **Backend health:** [https://medicfund-backend.onrender.com/health](https://medicfund-backend.onrender.com/health)

## Scope and limitations

- This is a Testnet deployment for development and review, not a production deployment.
- The contract records public payment metadata; it does not hold or transfer funds.
- The backend now performs read-only `get_request` and `get_receipt` simulations against this registry, and the frontend displays whether a payment request exists in the registry. Configure `MEDICFUND_REGISTRY_CONTRACT_ID`, `STELLAR_SOROBAN_RPC_URL`, and a funded public `STELLAR_REGISTRY_SOURCE_ADDRESS` in the backend environment.
- Request creation and receipt recording are not yet submitted to the registry. The backend stores request metadata and verified receipt data in Neon Postgres, while payment verification remains Horizon-based.
- The current source changes add contract tests and CI checks but do not change the deployed contract behavior or Wasm hash listed above.
- `record_receipt` requires authorization from both the configured admin and the payer. A backend-only transaction cannot satisfy the payer authorization, so the current receipt flow needs a deliberate redesign before app integration.
- The contract does not verify a Stellar payment itself. Any receipt is an admin attestation, not independent proof of settlement.
- Never store medical identities, diagnoses, documents, or deployer secrets on chain or in the repository.
