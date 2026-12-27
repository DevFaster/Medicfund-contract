# Contract implementation plan

## Intended role

Maintain an auditable registry of opaque payment request references and settlement receipts. The contract is not escrow and does not hold user funds.

## Stages

1. **Registry contract (implemented and deployed to Testnet):** admin initialization, provider allowlist, request creation, receipt recording, and public read methods. See the deployment record.
2. **Build and test workflows (implemented):** GitHub Actions builds Wasm and runs formatting plus a request-to-receipt lifecycle test on Linux. Local Windows test runs need the MSVC linker.
3. **Harden state machine:** add negative authorization, expiry, replay, and storage lifecycle tests before changing deployed behavior.
4. **Connect verifier:** define who may attest a payment and how to reduce dependence on a single backend admin.
5. **Testnet deployment (completed for prototype):** deployment and initialization transaction links are documented. This does not constitute a security review or production release.

## Explicit trust caveat

`record_receipt` records an authorized verifier's attestation. The contract does not itself prove that the separate payment transaction occurred. The frontend/API must show this distinction until a stronger design is implemented.

## Data rule

Never store patient names, diagnoses, health records, or documents on-chain. Use random opaque references only.
