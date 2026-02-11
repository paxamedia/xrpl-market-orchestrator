# Architecture

This document describes the layered architecture of the xrpl-market-orchestrator: how participants, the off-chain engine, and the XRPL ledger interact.

---

## Component diagram

```
                                    ┌──────────────────────────────────────┐
                                    │         Participant                   │
                                    │  • Signs EscrowCreate                 │
                                    │  • Submits to XRPL                    │
                                    └──────────────────┬───────────────────┘
                                                       │
                                                       ▼
┌─────────────────────────────────────────────────────────────────────────────────────────┐
│                              OFF-CHAIN ENGINE (Rust)                                     │
│                                                                                          │
│  ┌─────────────────┐   ┌─────────────────┐   ┌─────────────────────┐                    │
│  │ Ledger Listener │──▶│ Escrow Registry │──▶│ ConditionEvaluator  │                    │
│  │                 │   │                 │   │                     │                    │
│  │ • WebSocket     │   │ • State machine │   │ • Input: ext. data  │                    │
│  │ • Confirmations │   │ • Lifecycle     │   │ • Output: release / │                    │
│  │ • Reorg aware   │   │   transitions   │   │   cancel / hold     │                    │
│  └─────────────────┘   └─────────────────┘   └──────────┬──────────┘                    │
│                                                          │                               │
│                                                          ▼                               │
│  ┌─────────────────────────────┐     ┌─────────────────────────────┐                    │
│  │ EscrowFinish Executor       │     │ EscrowCancel Executor       │                    │
│  │ • Input: owner, sequence    │     │ • Input: owner, sequence    │                    │
│  │ • Idempotent submission     │     │ • Idempotent submission     │                    │
│  │ • Failure handling          │     │ • Failure handling          │                    │
│  └─────────────┬───────────────┘     └─────────────┬───────────────┘                    │
└────────────────┼───────────────────────────────────┼────────────────────────────────────┘
                 │                                   │
                 ▼                                   ▼
┌─────────────────────────────────────────────────────────────────────────────────────────┐
│                                 XRPL LEDGER                                              │
│  • Enforces escrow conditions  • Holds locked funds  • Processes Finish/Cancel/Payment   │
└─────────────────────────────────────────────────────────────────────────────────────────┘
```

---

## Component responsibilities

| Component | Responsibility |
|-----------|----------------|
| **Ledger Listener** | Subscribes to XRPL; emits confirmed EscrowCreate events; handles reorgs |
| **Escrow Registry** | Off-chain state machine; stores escrow records; drives lifecycle transitions |
| **ConditionEvaluator** | Deterministic policy: input (external data reference) → output (release / cancel / hold) |
| **EscrowFinish Executor** | Builds and submits EscrowFinish; idempotent; handles submission failures |
| **EscrowCancel Executor** | Builds and submits EscrowCancel; idempotent; handles submission failures |
| **XRPL Ledger** | Custody enforcement; Condition validation; immutable settlement |

---

## Data flow

1. **Create** — Engine prepares EscrowCreate parameters. Participant signs and submits to XRPL.
2. **Confirm** — Ledger Listener detects confirmed EscrowCreate; indexes into Escrow Registry.
3. **Evaluate** — ConditionEvaluator consumes registry state and external data; produces release / cancel / hold.
4. **Execute** — EscrowFinish Executor or EscrowCancel Executor submits transaction to ledger.
5. **Settle** — Ledger releases funds to Destination (Finish) or Owner (Cancel); registry transitions to terminal state.

---

## Rail summary

| XRPL primitive | Purpose |
|----------------|---------|
| **EscrowCreate** | Participant locks value with Condition; Destination = settlement account |
| **EscrowFinish** | Executor submits fulfillment; funds released to Destination |
| **EscrowCancel** | Executor cancels; funds returned to Owner |
| **Payment** | Distribution to participants per engine output (post-Finish) |
| **Condition / Fulfillment** | PREIMAGE-SHA-256; fulfillment held by settlement service |

---

## Design principles

- **Separation of concerns** — Registry, evaluation, and execution are distinct modules.
- **Deterministic evaluation** — ConditionEvaluator output is reproducible from inputs.
- **Ledger-enforced custody** — XRPL escrow primitives enforce locking and release.
- **Idempotent execution** — Executors tolerate duplicate submission attempts.
