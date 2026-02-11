# Compliance-Neutral Design Description

This document describes how the xrpl-market-orchestrator operates. It is informational. It does not assert or argue legality. Operators are responsible for their own compliance.

---

## What the engine does

- The engine coordinates XRPL-native escrows.
- Users initiate ledger transactions. They sign EscrowCreate with their own keys and submit to XRPL.
- Funds are locked by XRPL rules. The ledger enforces the Condition; the engine does not hold or move locked funds.
- Execution logic is off-chain. The ConditionEvaluator produces release/cancel/hold; the Executors submit EscrowFinish and EscrowCancel to the ledger.
- No balances are maintained by the engine. The registry tracks escrow state; it does not hold value. Settlement account receives funds only when the ledger releases them via EscrowFinish; the engine computes distribution and submits Payment transactions. Balances are ledger-held.

---

## Custody

| Phase | Engine role |
|-------|-------------|
| Before EscrowFinish | None. Funds in XRPL escrow. |
| At EscrowFinish | Settlement account receives released funds; engine submits Payment transactions. |
| After payouts | Settlement account balance returns to baseline. |

---

## Tone

Neutral. Informative. Calm. The engine is infrastructure. It is reusable. It is foundational. It does not take a position on regulatory classification.
