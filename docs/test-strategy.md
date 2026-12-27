# Contract test strategy

The test suite uses Soroban’s `Env` and generated contract client. It exercises state transitions without connecting to Stellar Testnet.

| Test module | Behavior covered |
| --- | --- |
| Lifecycle | Initialize, authorize provider, create request, record receipt, and read updated state. |
| Authorization | Reject an unlisted provider and a duplicate reference. |
| Validation | Reject a zero amount and an empty reference. |
| Expiry | Reject a receipt after the due ledger, preserve unpaid state, and reject a second receipt. |

Run locally:

```sh
cargo fmt --all -- --check
cargo test --workspace
```

The Linux GitHub Actions job runs these checks on relevant pushes and pull requests. The current suite does not replace a security review, test every authorization context, or validate storage behavior against a long-running public network.
