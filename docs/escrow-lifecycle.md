# Escrow Lifecycle

This document describes the XRPL escrow lifecycle and provides a concrete, end-to-end flow example.

---

## End-to-end flow (traceable)

| Step | Actor | Action | Traceability |
|------|-------|--------|--------------|
| **1** | Participant / Engine | Construct EscrowCreate: `Amount`, `Destination`, `Condition`, `CancelAfter`, `FinishAfter` (optional). Participant signs and submits to XRPL. | Tx submitted; hash available |
| **2** | XRPL Ledger | Confirms EscrowCreate transaction. Funds locked on-ledger. | Ledger validated; tx hash + sequence in metadata |
| **3** | Ledger Listener | Receives validated ledger event. Parses EscrowCreate from transaction stream. Indexes escrow. | WebSocket subscription; `ledger` + `transaction` stream |
| **4** | Escrow Registry | Creates escrow record: escrow ID, source, destination, amount, timestamps, Condition reference, status = `LOCKED`. | Registry INSERT; record persisted |
| **5** | ConditionEvaluator | Evaluates state: registry + external data reference. Output: `release` / `cancel` / `hold`. | Deterministic; inputs logged; output logged |
| **6** | EscrowFinish Executor (if release) | Builds EscrowFinish: Owner, OfferSequence, Condition, Fulfillment. Submits to XRPL. On success, registry transitions to `RELEASED`. | Tx hash; idempotent key = (owner, sequence) |
| **6** | EscrowCancel Executor (if cancel) | Builds EscrowCancel: Owner, OfferSequence. Submits to XRPL. On success, registry transitions to `CANCELLED`. | Tx hash; idempotent key = (owner, sequence) |

---

## Flow diagram (sequence)

```
Participant     Engine (Params)    XRPL Ledger    Ledger Listener    Registry    ConditionEvaluator    Executor
     │                │                  │                │             │               │                 │
     │ 1. Request params                │                │             │               │                 │
     │───────────────>│                  │                │             │               │                 │
     │                │                  │                │             │               │                 │
     │ 2. Sign & submit EscrowCreate    │                │             │               │                 │
     │─────────────────────────────────>│                │             │               │                 │
     │                │                  │                │             │               │                 │
     │                │                  │ 3. Confirm     │             │               │                 │
     │                │                  │───────────────>│             │               │                 │
     │                │                  │                │ 4. Index    │               │                 │
     │                │                  │                │────────────>│               │                 │
     │                │                  │                │             │ 5. Evaluate   │                 │
     │                │                  │                │             │──────────────>│                 │
     │                │                  │                │             │  release/cancel│                 │
     │                │                  │                │             │               │ 6. Submit       │
     │                │                  │                │             │               │────────────────>│
     │                │                  │<──────────────────────────────────────────────────────────────│
     │                │                  │ EscrowFinish / EscrowCancel  │               │                 │
```

---

## EscrowCreate (participant signs)

| Field | Purpose |
|-------|---------|
| `Amount` | Value to lock (XRP or issued token) |
| `Destination` | Settlement account address |
| `Condition` | PREIMAGE-SHA-256; fulfillment held by settlement service |
| `CancelAfter` | Ripple epoch; escrow can be cancelled after this time |
| `FinishAfter` | Optional; earliest time for EscrowFinish |

The engine prepares parameters; the participant signs and submits. Funds are locked on-ledger.

---

## EscrowFinish (executor submits)

| Field | Value |
|-------|-------|
| `Owner` | Address that created the escrow |
| `OfferSequence` | Sequence number of the EscrowCreate transaction |
| `Condition` | Same as EscrowCreate |
| `Fulfillment` | Preimage matching the Condition |

Ledger validates fulfillment; on success, escrowed value is released to Destination.

---

## EscrowCancel (executor submits)

| Field | Value |
|-------|-------|
| `Owner` | Address that created the escrow |
| `OfferSequence` | Sequence number of the EscrowCreate transaction |

Escrowed value is returned to Owner. No fulfillment required.

---

## Escrow identification

- **Escrow ID** — Derived from EscrowCreate transaction hash and sequence (from tx metadata).
- **Registry** — Off-chain engine maintains registry; see [Escrow Registry](escrow-registry.md).

---

## Trust lines (issued tokens)

When using issued tokens:

- **Participant** — Must hold trust line to token issuer before EscrowCreate.
- **Settlement account** — Must hold trust line to receive and send the token.

TokenEscrow amendment enables escrowing issued tokens on XRPL.
