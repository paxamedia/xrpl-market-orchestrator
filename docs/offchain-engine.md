# Off-Chain Engine

This document describes the Rust-based off-chain engine: its role, structure, and how it connects to the Ledger Listener, Escrow Registry, ConditionEvaluator, and Executors. See the linked specs for full detail.

---

## Role

The engine coordinates XRPL escrows. It does not hold keys to locked funds. It:

- Tracks escrow state in the Escrow Registry
- Consumes ledger events via the Ledger Listener
- Evaluates conditions via the ConditionEvaluator (release / cancel / hold)
- Submits EscrowFinish and EscrowCancel via the Executors

---

## Structure (Rust)

```
backend/
├── src/
│   ├── main.rs
│   ├── config.rs
│   ├── xrpl/
│   │   ├── escrow_create.rs      # EscrowCreate parameter preparation
│   │   ├── ledger_listener.rs    # WebSocket subscription; emits EscrowCreateConfirmed, etc.
│   │   ├── escrow_finish_executor.rs
│   │   └── escrow_cancel_executor.rs
│   ├── policy/
│   │   └── condition_evaluator.rs   # Deterministic: (registry, external_data) → release/cancel/hold
│   └── storage/
│       └── registry.rs              # Escrow Registry implementation
└── Cargo.toml
```

---

## Component references

| Component | Specification |
|-----------|---------------|
| Ledger Listener | [ledger-listener.md](ledger-listener.md) |
| Escrow Registry | [escrow-registry.md](escrow-registry.md) |
| ConditionEvaluator | [condition-evaluator.md](condition-evaluator.md) |
| EscrowFinish Executor | [executors.md](executors.md) |
| EscrowCancel Executor | [executors.md](executors.md) |

---

## Flow

1. Ledger Listener receives confirmed EscrowCreate → emits `EscrowCreateConfirmed` → Registry inserts record.
2. ConditionEvaluator runs (triggered by schedule, event, or external data). Input: registry snapshot, external data. Output: release / cancel / hold.
3. If release: EscrowFinish Executor builds and submits EscrowFinish. On confirm, Registry transitions to RELEASED.
4. If cancel: EscrowCancel Executor builds and submits EscrowCancel. On confirm, Registry transitions to CANCELLED.
5. If hold: no action; await next evaluation.

---

## Extensibility

- **ConditionEvaluator** — Operators plug in evaluation policies (time-based, oracle-based, manual). Input/output contract is fixed; policy logic is pluggable.
- **Registry storage** — Backend can use SQLite, PostgreSQL, or other storage; schema and state machine in [escrow-registry.md](escrow-registry.md) are the contract.
- **Executors** — Failure handling and retry logic are configurable; idempotency and input contract are fixed.
