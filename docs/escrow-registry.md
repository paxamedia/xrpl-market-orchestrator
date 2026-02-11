# Off-Chain Escrow Registry

This document defines the escrow registry schema, status enum, and lifecycle state machine. Engineers use this as the execution standard for off-chain state.

---

## Schema

| Field | Type | Description |
|-------|------|-------------|
| `escrow_id` | string | Unique identifier: `{tx_hash}:{sequence}` from EscrowCreate |
| `source_account` | string | XRPL address that created the escrow (Owner) |
| `destination_account` | string | XRPL address receiving funds on EscrowFinish |
| `amount` | string | Value locked (XRP drops or issued token amount) |
| `currency` | string | `XRP` or `{currency_code}:{issuer}` for issued tokens |
| `finish_after` | uint32 \| null | Ripple epoch; null if not set |
| `cancel_after` | uint32 | Ripple epoch; escrow cancelable after this time |
| `condition` | string | Condition (hex); PREIMAGE-SHA-256 |
| `condition_reference` | string | Reference to stored fulfillment (opaque; used by executor) |
| `status` | enum | See [Status enum](#status-enum) |
| `settlement_state` | enum | See [Settlement state](#settlement-state) |
| `created_at` | timestamp | When registry record was created |
| `updated_at` | timestamp | Last status transition |
| `finish_tx_hash` | string \| null | Tx hash of EscrowFinish, when applied |
| `cancel_tx_hash` | string \| null | Tx hash of EscrowCancel, when applied |

---

## Status enum

| Value | Meaning |
|-------|---------|
| `PENDING` | EscrowCreate submitted but not yet confirmed on ledger |
| `LOCKED` | EscrowCreate confirmed; funds locked on-ledger; awaiting evaluation |
| `RELEASED` | EscrowFinish submitted and confirmed; funds at Destination |
| `CANCELLED` | EscrowCancel submitted and confirmed; funds returned to Owner |
| `EXPIRED` | CancelAfter passed; escrow cancelable (registry state; does not change ledger) |
| `PENDING_REORG_REVIEW` | Ledger reorg detected; affected escrow under review; do not process until resolved |
| `INVALID` | EscrowCreate reverted (reorg) or escrow not found on ledger; terminal; no further action |

---

## Settlement state

| Value | Meaning |
|-------|---------|
| `AWAITING_EVALUATION` | LOCKED; ConditionEvaluator has not yet produced release/cancel/hold |
| `HOLD` | ConditionEvaluator output = hold; no executor action |
| `QUEUED_FINISH` | ConditionEvaluator output = release; EscrowFinish queued or in flight |
| `QUEUED_CANCEL` | ConditionEvaluator output = cancel; EscrowCancel queued or in flight |
| `FINISHED` | EscrowFinish confirmed |
| `CANCELLED` | EscrowCancel confirmed |

---

## State machine

```
                    ┌─────────────┐
                    │   PENDING   │
                    └──────┬──────┘
                           │ Ledger confirms EscrowCreate
                           ▼
                    ┌─────────────┐
          ┌─────────│   LOCKED    │─────────┐
          │         └──────┬──────┘         │
          │                │                │
          │                │ Evaluator:     │ Evaluator:
          │                │ release        │ cancel
          │                ▼                ▼
          │         ┌─────────────┐   ┌─────────────┐
          │         │ QUEUED_     │   │ QUEUED_     │
          │         │ FINISH      │   │ CANCEL      │
          │         └──────┬──────┘   └──────┬──────┘
          │                │                │
          │                │ EscrowFinish   │ EscrowCancel
          │                │ confirmed      │ confirmed
          │                ▼                ▼
          │         ┌─────────────┐   ┌─────────────┐
          │         │  RELEASED   │   │  CANCELLED  │
          │         └─────────────┘   └─────────────┘
          │
          │ Evaluator: hold (or CancelAfter not yet reached)
          │
          └──────────► (remains LOCKED; settlement_state = HOLD or AWAITING_EVALUATION)
```

---

## Lifecycle transitions

| From | To | Trigger |
|------|-----|---------|
| PENDING | LOCKED | Ledger Listener receives confirmed EscrowCreate |
| LOCKED | QUEUED_FINISH | ConditionEvaluator output = release |
| LOCKED | QUEUED_CANCEL | ConditionEvaluator output = cancel |
| LOCKED | LOCKED | ConditionEvaluator output = hold; settlement_state = HOLD |
| QUEUED_FINISH | RELEASED | EscrowFinish tx confirmed on ledger |
| QUEUED_CANCEL | CANCELLED | EscrowCancel tx confirmed on ledger |
| LOCKED, QUEUED_* | PENDING_REORG_REVIEW | LedgerReorg event for affected ledger range |
| PENDING_REORG_REVIEW | LOCKED, QUEUED_* | Reorg resolved; escrow still on canonical chain |
| PENDING_REORG_REVIEW | INVALID | EscrowCreate reverted; escrow no longer on ledger |

---

## Constraints

- **Idempotency** — A given `(source_account, sequence)` maps to at most one registry record. Re-processing the same EscrowCreate confirmation must not duplicate records.
- **Immutability** — Terminal states (`RELEASED`, `CANCELLED`) are final; no transitions out.
- **Auditability** — All transitions logged with timestamp, previous status, new status, and trigger.
