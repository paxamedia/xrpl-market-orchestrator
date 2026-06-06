# Developer Guide

This guide covers setup, extension points, and testing for the xrpl-market-orchestrator.

---

## Prerequisites

- Rust (latest stable)
- Access to an XRPL node (mainnet, testnet, or devnet)
- Wallet capable of signing XRPL transactions (e.g. Xumm, other XRPL-compatible wallets)

---

## Environment variables

| Variable | Description |
|----------|-------------|
| `XRPL_WS_URL` | XRPL WebSocket endpoint (e.g. `wss://xrplcluster.com`, `wss://s.altnet.rippletest.net:51233`) |
| `XRPL_RELAYER_SEED` | Settlement account seed for signing EscrowFinish and EscrowCancel |
| `XRPL_TOKEN_ISSUER` | Token issuer address (when using issued tokens; optional) |
| `XRPL_PLATFORM_POOL_ADDRESS` | Destination address for escrowed funds |
| `XRPL_CONFIRMATION_DEPTH` | Validated-ledger confirmations before finality (optional; default 1) |

---

## Devnet setup

```bash
./scripts/devnet-setup.sh
```

Configures a local XRPL devnet for development and testing.

---

## Running the engine

```bash
cd backend
cargo run
```

Starts the Ledger Listener and exposes the API for ConditionEvaluator triggers and Executor invocation.

---

## WalletConnect integration

`frontend/walletconnect/example.ts` demonstrates:

- Connecting a participant's XRPL wallet
- Requesting signature of EscrowCreate with engine-provided parameters
- Submitting the signed transaction to the ledger

---

## Extension points

### Adding a ConditionEvaluator policy

1. Implement the `ConditionEvaluator` trait in a new module under `backend/src/policy/` (see `time_based.rs` for the bundled reference policy).
2. Consume `registry_snapshot` and `external_data_ref` / `external_data_value`.
3. Produce deterministic `release` / `cancel` / `hold` per [condition-evaluator.md](condition-evaluator.md).
4. Register the policy with the engine in `main.rs`.

### Registry storage

1. Implement the registry interface (schema and state machine per [escrow-registry.md](escrow-registry.md)).
2. Use SQLite, PostgreSQL, or other storage as needed.
3. Ensure idempotency and auditable transitions.

### Executor configuration

- Adjust retry logic and backoff in `escrow_finish_executor.rs` and `escrow_cancel_executor.rs`.
- Configure confirmation depth in the Ledger Listener.
- Do not change idempotency semantics or input contracts.

---

## Testing

### Unit tests

```bash
cd backend
cargo test
```

Covers ConditionEvaluator policies, registry transitions, and executor idempotency logic.

### Integration tests

1. Start devnet with `./scripts/devnet-setup.sh`.
2. Run integration tests against devnet.
3. Verify full flow: EscrowCreate → Ledger Listener → Registry → ConditionEvaluator → Executor → confirm.

### Simulation

Use devnet to simulate:

- Multiple participants creating escrows
- ConditionEvaluator producing release and cancel
- Executors submitting Finish and Cancel
- Registry state reconciliation with ledger

---

## Documentation index

| Document | Description |
|----------|-------------|
| [architecture.md](architecture.md) | Component diagram and responsibilities |
| [escrow-lifecycle.md](escrow-lifecycle.md) | End-to-end flow and lifecycle |
| [escrow-creation-example.md](escrow-creation-example.md) | Pseudocode and code examples |
| [escrow-registry.md](escrow-registry.md) | Schema, status enum, state machine |
| [ledger-listener.md](ledger-listener.md) | Events, WebSocket, reorg handling |
| [condition-evaluator.md](condition-evaluator.md) | Deterministic policy engine |
| [executors.md](executors.md) | EscrowFinish and EscrowCancel executors |
| [offchain-engine.md](offchain-engine.md) | Engine structure and component wiring |
| [threat-model.md](threat-model.md) | Assets, threats, mitigations |
| [compliance.md](compliance.md) | Compliance-neutral design description |

---

## Further reading

- [XRPL Escrow](https://xrpl.org/escrow.html)
- [XRPL Condition and Fulfillment](https://xrpl.org/escrow.html#escrow-condition-and-fulfillment)
