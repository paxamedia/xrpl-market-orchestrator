# Escrow Creation Flow Example

Concrete, traceable end-to-end example. Per Step 1–6 in [escrow-lifecycle.md](escrow-lifecycle.md).

---

## Pseudocode (traceable)

```rust
// Step 1: Engine prepares EscrowCreate params; participant signs and submits
let params = EscrowCreateParams::new(
    "1000000",           // amount (XRP drops)
    SETTLEMENT_ACCOUNT,
    condition_hex,
    cancel_after_epoch,
    Some(finish_after_epoch),
);
let signed_tx = participant.sign_escrow_create(&params);
let tx_hash = xrpl.submit(&signed_tx).await?;

// Step 2: XRPL confirms (ledger validated)
// ... participant waits for confirmation via wallet / tx_hash lookup ...

// Step 3: Ledger Listener receives validated event
// WebSocket subscription: transactions stream
// Filter: tx_type == EscrowCreate, result == tesSUCCESS

// Step 4: Registry stores escrow record
let payload = EscrowCreateConfirmedPayload {
    tx_hash: "ABC123...",
    sequence: 12345,
    owner: "rParticipant...",
    destination: SETTLEMENT_ACCOUNT,
    amount: "1000000",
    currency: "XRP",
    finish_after: Some(finish_after_epoch),
    cancel_after: cancel_after_epoch,
    condition: condition_hex,
    ledger_index: 75000000,
};
let record = payload.to_escrow_record("fulfillment_ref");
registry.insert(record).await?;

// Step 5: ConditionEvaluator evaluates state
let input = EvaluationInput {
    escrow_id: "ABC123...:12345",
    registry_snapshot: registry.get_snapshot(&escrow_id).await?,
    external_data_ref: "time:ripple_epoch",
    external_data_value: json!(75000001),
};
let output = condition_evaluator.evaluate(input).await;
// output.decision == Decision::Release

// Step 6: Executor prepares and submits EscrowFinish
let input = EscrowFinishInput {
    owner: "rParticipant...",
    offer_sequence: 12345,
    condition: condition_hex,
    fulfillment: preimage_hex,
};
let tx_hash = finish_executor.execute(input).await?;
// registry transitions to RELEASED; finish_tx_hash set
```

---

## Rust usage (backend)

```rust
use xrpl_market_orchestrator::xrpl::EscrowCreateParams;

// Participant-facing: engine returns params for wallet to sign
let params = EscrowCreateParams::new(
    "1000000",
    &config.xrpl_platform_pool_address,
    &condition,
    cancel_after,
    Some(finish_after),
);
// params serializes to JSON for WalletConnect / wallet SDK
```

---

## Traceability

| Step | Trace Key |
|------|-----------|
| 1 | `tx_hash` (EscrowCreate) |
| 2 | Ledger validated; `tx_hash` + `sequence` in metadata |
| 3 | WebSocket `transaction` event |
| 4 | `escrow_id` = `{tx_hash}:{sequence}` in registry |
| 5 | `EvaluationOutput.decision` + `reason` logged |
| 6 | `finish_tx_hash` stored in registry; idempotency key `{owner}:{sequence}` |
