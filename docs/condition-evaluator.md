# ConditionEvaluator

This document describes the deterministic policy engine that evaluates escrow state and produces execution decisions. It is generic: no domain-specific language (e.g. markets, events) is used. Input → external data reference. Output → release / cancel / hold.

---

## Role

The ConditionEvaluator consumes:

- **Registry state** — Escrow records (status, timestamps, amounts, participants).
- **External data reference** — Opaque pointer to off-chain or on-chain data (e.g. oracle result, time threshold, manual trigger). The evaluator does not fetch data; it receives a reference and a pre-fetched value.

It produces a **deterministic output** per escrow: `release`, `cancel`, or `hold`.

---

## Interface

| Input | Type | Description |
|-------|------|-------------|
| `escrow_id` | string | Escrow to evaluate |
| `registry_snapshot` | object | Relevant escrow record + related records |
| `external_data_ref` | string | Reference (e.g. `oracle:123`, `time:ripple_epoch`, `manual:auth_token`) |
| `external_data_value` | any | Pre-fetched value corresponding to the reference |

| Output | Type | Description |
|--------|------|-------------|
| `decision` | enum | `release` \| `cancel` \| `hold` |
| `reason` | string | Human-readable rationale (for logging/audit) |

---

## Output semantics

| Decision | Meaning |
|----------|---------|
| `release` | Condition is satisfied; EscrowFinish Executor may submit EscrowFinish. |
| `cancel` | Condition is not satisfied and cancellation is appropriate; EscrowCancel Executor may submit EscrowCancel. |
| `hold` | Neither release nor cancel; await further evaluation (e.g. time, data, manual input). |

---

## Determinism

- Given the same `escrow_id`, `registry_snapshot`, `external_data_ref`, and `external_data_value`, the output **must** be identical.
- No randomness, no system clock (use provided timestamps or external_data_value for time).
- Enables auditability and reproducible evaluation.

---

## Default implementation

The engine ships with `policy::TimeBasedEvaluator` as the bundled default
(`backend/src/policy/time_based.rs`). It implements the time-based policy below:
`now` is supplied as `external_data_value` (a Ripple epoch) so the evaluator never
reads the system clock and stays deterministic.

## Extensibility

Operators plug in evaluation policies. Examples:

- **Time-based** (the bundled default) — `release` when `finish_after <= now <= cancel_after`; `cancel` when `now > cancel_after`; otherwise `hold`.
- **Oracle-based** — `external_data_ref = "oracle:id"`; release if oracle returns success; cancel if oracle returns failure or timeout.
- **Manual** — `external_data_ref = "manual:auth"`; release or cancel only when authorized operator provides valid auth token.

The engine remains agnostic to the policy logic; it only requires a deterministic function: `(registry_snapshot, external_data_ref, external_data_value) → (decision, reason)`.
