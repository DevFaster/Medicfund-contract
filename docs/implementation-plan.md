# Contract implementation plan

## Intended role

Maintain an auditable registry of opaque payment request references and settlement receipts. The contract is not escrow and does not hold user funds.

## Stages

1. **Registry scaffold (current):** admin initialization, provider allowlist, request creation, receipt recording, and public read methods.
2. **Verify Soroban SDK compatibility:** pin a currently supported SDK and Stellar CLI toolchain; compile and review the Wasm output.
3. **Harden state machine:** decide request identifiers, asset representation, precision, expiration, authorization, replay prevention, and provider onboarding.
4. **Connect verifier:** define who may attest a payment and how to reduce dependence on a single backend admin.
5. **Testnet deployment:** publish reproducible deployment and verification instructions after security review.

## Explicit trust caveat

`record_receipt` records an authorized verifier's attestation. The contract does not itself prove that the separate payment transaction occurred. The frontend/API must show this distinction until a stronger design is implemented.

## Data rule

Never store patient names, diagnoses, health records, or documents on-chain. Use random opaque references only.
