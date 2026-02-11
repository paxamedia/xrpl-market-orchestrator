# Ledger Listener

This document specifies the Ledger Listener: what it monitors, how it connects, what it emits, and how it handles reorgs. This component is critical for registry integrity.

---

## Transport

| Aspect | Specification |
|--------|---------------|
| **Method** | WebSocket |
| **Endpoint** | Configurable via `XRPL_WS_URL` (e.g. `wss://xrplcluster.com`, `wss://s.altnet.rippletest.net:51233`) |
| **Streams** | `ledger` (closed ledgers) and `transactions` (validated transactions) |

Polling is not used. The listener subscribes to the XRPL WebSocket API and receives push notifications for validated ledger closures and transactions.

---

## Events monitored

| Event | Source | Use |
|-------|--------|-----|
| `ledgerClosed` | `ledger` stream | Ledger index; used for confirmation depth and reorg detection |
| `transaction` | `transactions` stream | Filter for `EscrowCreate`; extract tx hash, sequence, escrow params |
| `transaction` | `transactions` stream | Filter for `EscrowFinish`, `EscrowCancel`; update registry on confirmation |

---

## Confirmations

| Requirement | Value |
|-------------|-------|
| **Validation** | Transaction must appear in a validated ledger (not just proposed) |
| **Confirmation depth** | Configurable; default = 1 (single validated ledger). Operators may require N validated ledgers for high-value flows. |
| **Finality** | XRPL consensus is final; no probabilistic finality. Once validated, transactions are immutable unless a ledger reorg occurs. |

---

## Reorg handling

XRPL ledgers are generally irreversible; reorgs are rare but possible during consensus anomalies.

| Scenario | Behavior |
|----------|----------|
| **Reorg detected** | Ledger Listener tracks ledger index. If a previously validated ledger is superseded (reorg), the listener marks affected escrows as `PENDING_REORG_REVIEW`. |
| **EscrowCreate reverted** | If EscrowCreate tx is no longer in the canonical chain: remove or mark registry record as `INVALID`; do not process further. |
| **EscrowFinish/Cancel reverted** | If Finish/Cancel tx is reverted: revert registry status from `RELEASED`/`CANCELLED` back to `QUEUED_FINISH`/`QUEUED_CANCEL`; executor may retry submission. |
| **Detection method** | Compare ledger hashes/index ordering; XRPL provides `ledger_index` and validation status. Reorg detection relies on node behavior or explicit reorg notification if supported. |

---

## Internal emissions

The Ledger Listener emits internal events consumed by the Escrow Registry:

| Event | Payload | Consumer |
|-------|---------|----------|
| `EscrowCreateConfirmed` | `{ tx_hash, sequence, owner, destination, amount, currency, finish_after, cancel_after, condition, ledger_index }` | Escrow Registry (INSERT) |
| `EscrowFinishConfirmed` | `{ owner, sequence, tx_hash, ledger_index }` | Escrow Registry (transition to RELEASED) |
| `EscrowCancelConfirmed` | `{ owner, sequence, tx_hash, ledger_index }` | Escrow Registry (transition to CANCELLED) |
| `LedgerReorg` | `{ from_index, to_index }` | Escrow Registry (trigger reorg review for affected records) |

---

## Filtering

- Only `EscrowCreate`, `EscrowFinish`, and `EscrowCancel` transaction types are processed.
- Optionally filter by `Destination` (settlement account) to ignore escrows not relevant to this orchestrator.
- Transactions with `tesSUCCESS` result are processed; failed transactions are ignored.
