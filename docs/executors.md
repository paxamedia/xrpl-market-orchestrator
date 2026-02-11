# Executors

This document specifies the EscrowFinish Executor and EscrowCancel Executor: input parameters, signature model, submission flow, failure handling, and idempotency.

---

## EscrowFinish Executor

### Purpose

Builds and submits EscrowFinish transactions to the XRPL ledger. Releases escrowed funds to the Destination account when the ConditionEvaluator outputs `release`.

---

### Input parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `owner` | string | yes | XRPL address that created the escrow |
| `offer_sequence` | uint32 | yes | Sequence number of the EscrowCreate transaction |
| `condition` | string | yes | Condition (hex); must match EscrowCreate |
| `fulfillment` | string | yes | Preimage (hex) matching the Condition |
| `idempotency_key` | string | yes | `{owner}:{offer_sequence}`; prevents duplicate submission |

---

### Signature model

- The executor uses the **settlement account** key (configured via `XRPL_RELAYER_SEED` or equivalent) to sign EscrowFinish.
- The executor does not sign on behalf of the participant; the participant already signed EscrowCreate. EscrowFinish is signed by the entity holding the fulfillment (the settlement service).

---

### Submission flow

1. Lookup escrow in registry by `(owner, offer_sequence)`.
2. Verify status is `QUEUED_FINISH`; abort if terminal or inconsistent.
3. Build EscrowFinish transaction: `Owner`, `OfferSequence`, `Condition`, `Fulfillment`.
4. Sign with settlement account key.
5. Submit to XRPL (rippled or via WebSocket).
6. On `tesSUCCESS`: update registry to `RELEASED`; set `finish_tx_hash`.
7. On failure: log; do not transition registry; return error for retry.

---

### Failure handling

| Failure | Behavior |
|---------|----------|
| `tecNO_ENTRY` | Escrow not found on ledger; mark registry as `INVALID` or `FAILED`; alert. |
| `tecCRYPTOCONDITION_IMPOSSIBLE` | Fulfillment does not match Condition; abort; do not retry; security audit. |
| `tefPAST_SEQ` | Sequence already used (e.g. escrow already finished); check ledger; sync registry; treat as idempotent success. |
| Network / timeout | Retry with exponential backoff; idempotency key prevents double execution. |
| Ledger full / overloaded | Retry; consider fee escalation. |

---

### Idempotency

- **Key**: `{owner}:{offer_sequence}`.
- Before submitting, check registry for existing `finish_tx_hash`. If present, treat as already executed; do not resubmit.
- If submit returns `tefPAST_SEQ` or equivalent "already applied" response, treat as success; update registry.
- Duplicate requests with same idempotency key return success without creating additional transactions.

---

## EscrowCancel Executor

### Purpose

Builds and submits EscrowCancel transactions. Returns escrowed funds to the Owner when the ConditionEvaluator outputs `cancel`.

---

### Input parameters

| Parameter | Type | Required | Description |
|-----------|------|----------|-------------|
| `owner` | string | yes | XRPL address that created the escrow |
| `offer_sequence` | uint32 | yes | Sequence number of the EscrowCreate transaction |
| `idempotency_key` | string | yes | `{owner}:{offer_sequence}`; prevents duplicate submission |

---

### Signature model

- Settlement account signs EscrowCancel. No fulfillment required.

---

### Submission flow

1. Lookup escrow in registry by `(owner, offer_sequence)`.
2. Verify status is `QUEUED_CANCEL`; abort if terminal or inconsistent.
3. Build EscrowCancel transaction: `Owner`, `OfferSequence`.
4. Sign with settlement account key.
5. Submit to XRPL.
6. On `tesSUCCESS`: update registry to `CANCELLED`; set `cancel_tx_hash`.
7. On failure: log; do not transition registry; return error for retry.

---

### Failure handling

| Failure | Behavior |
|---------|----------|
| `tecNO_ENTRY` | Escrow not found; mark registry; alert. |
| `tecTOO_EARLY` | CancelAfter not yet reached; hold and retry later. |
| `tefPAST_SEQ` | Already cancelled or finished; sync registry; treat as idempotent success. |
| Network / timeout | Retry with backoff. |

---

### Idempotency

- Same model as EscrowFinish: `{owner}:{offer_sequence}`.
- Check for existing `cancel_tx_hash` before submit.
- Duplicate requests return success without resubmitting.
