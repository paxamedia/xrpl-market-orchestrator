# Threat Model

This document identifies assets, threats, and mitigations for the xrpl-market-orchestrator. A threat model separates serious infrastructure from hobby projects.

---

## Assets

| Asset | Description |
|-------|-------------|
| **Locked funds** | Value held in XRPL escrows; participants expect release or refund per engine output |
| **Settlement account keys** | Private keys used to sign EscrowFinish and EscrowCancel; compromise allows unauthorized release or cancellation |
| **Fulfillment secrets** | Preimages for PREIMAGE-SHA-256 conditions; compromise allows anyone to EscrowFinish |
| **Off-chain registry integrity** | Correctness of escrow state; incorrect state can trigger wrong execution (e.g. cancel instead of release) |
| **External data inputs** | Data fed to ConditionEvaluator; tampering can produce incorrect release/cancel decisions |

---

## Threats

| Threat | Description |
|--------|-------------|
| **Backend compromise** | Attacker gains control of engine host; can exfiltrate keys, modify registry, or submit fraudulent transactions |
| **Key compromise** | Settlement account private key or fulfillment secret leaked; attacker can EscrowFinish without authorization |
| **Double execution** | Same EscrowFinish or EscrowCancel submitted twice; idempotency must prevent duplicate ledger transactions |
| **Race conditions** | Concurrent evaluation or execution; two processes both attempt to finish the same escrow; must be serialized or idempotent |
| **Denial of service** | Engine unavailable; Ledger Listener down; registry unreachable; participants cannot progress to settlement |
| **Incorrect resolution** | ConditionEvaluator produces wrong output (release when cancel, cancel when release) due to bad external data or logic bug |
| **Registry desync** | Registry state diverges from ledger (e.g. missed confirmation, reorg); executor may submit invalid or redundant transactions |
| **Reorg** | Ledger reorganization invalidates previously confirmed transactions; must detect and reconcile |

---

## Mitigations

| Mitigation | Applies to |
|------------|------------|
| **Ledger-enforced conditions** | Key compromise; fulfillment secret leak. XRPL enforces that only valid fulfillment can release; no backend override. Participants lock with Condition; only holder of fulfillment can finish. |
| **Deterministic resolution** | Incorrect resolution. ConditionEvaluator is deterministic; same inputs → same output. Auditable, reproducible. |
| **Idempotent execution** | Double execution; race conditions. Executors use idempotency keys; duplicate requests return success without resubmitting. |
| **Logging and audit trail** | All threats. State transitions, executor submissions, and evaluation decisions logged. Enables forensic analysis. |
| **Auditable state transitions** | Registry desync; incorrect resolution. State machine is defined; transitions are logged with trigger and timestamp. |
| **Reorg handling** | Reorg. Ledger Listener detects reorgs; registry marks affected records for review; no blind trust of stale state. |
| **Separation of keys** | Backend compromise. Settlement keys and fulfillment storage should be isolated (e.g. HSM, separate secret manager). Minimize blast radius. |
| **External data validation** | Incorrect resolution. Validate and constrain external data inputs; document trust assumptions for oracles and data sources. |
| **Confirmation depth** | Reorg; registry desync. Configurable confirmation depth before treating transactions as final. |

---

## Assumptions

- XRPL consensus is secure; ledger state is the source of truth for on-chain escrows.
- Settlement account key and fulfillment storage are protected by operational controls (key management, access control).
- External data sources (oracles, time) are specified and trusted per deployment; ConditionEvaluator policy defines trust boundaries.
- Network connectivity to XRPL node is maintained; WebSocket reconnection is implemented for resilience.
