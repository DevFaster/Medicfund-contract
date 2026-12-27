# Proposed contributor issues

These are drafts to publish after the repository is accepted into a Wave. Contract changes need focused review because public state and authorization are involved.

## 1. Test unauthorized admin and provider calls

**Goal:** Prove the allowlist and admin checks reject unauthorized callers.

**Acceptance criteria:** Add negative authorization tests for initialization, provider authorization, request creation, and receipt recording using Soroban auth test utilities.

## 2. Test exact due-ledger boundary behavior

**Goal:** Lock down the request state machine at ledger boundaries.

**Acceptance criteria:** Cover the exact due-ledger boundary and confirm the request state remains unchanged after a rejected late receipt.

## 3. Review provider allowlist storage growth

**Goal:** Determine whether the instance `Vec<Address>` remains safe as provider count grows.

**Acceptance criteria:** Document current size/TTL constraints, provide a storage migration design, and do not change deployed storage keys without an upgrade plan.

## 4. Add request reference and metadata bounds

**Goal:** Limit public storage and malformed references.

**Acceptance criteria:** Define byte/character limits and allowed reference format, test boundaries, and document compatibility with the backend-generated reference.

## 5. Add contract event design for lifecycle changes

**Goal:** Evaluate event indexing for request creation and receipt recording.

**Acceptance criteria:** Propose event topics and payloads that contain only already-public payment metadata, document privacy implications, and add tests before implementation.

## 6. Add asset and amount representation tests

**Goal:** Clarify how issued assets and decimal precision map to Soroban request amounts.

**Acceptance criteria:** Document stroop/unit conversion, test supported assets and precision boundaries, and reject unsupported representations.

## 7. Add a versioned deployment checklist

**Goal:** Make Testnet redeployments reviewable and reproducible.

**Acceptance criteria:** Record source revision, Wasm hash, network, deployment transaction, initialization, and frontend/backend configuration updates. Never include secret keys.

## 8. Document verifier trust alternatives

**Goal:** Explore reducing dependence on one backend administrator.

**Acceptance criteria:** Compare multisig, threshold attestations, and client-authorized verification with explicit tradeoffs; do not silently change current authorization.
