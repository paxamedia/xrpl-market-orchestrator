//! xrpl-market-orchestrator. Off-chain engine that coordinates XRPL escrows.
//! Per docs/architecture.md, docs/offchain-engine.md.

use std::collections::HashMap;
use std::sync::Arc;

use chrono::Utc;
use tracing_subscriber::EnvFilter;
use xrpl_market_orchestrator::config::Config;
use xrpl_market_orchestrator::policy::{
    ConditionEvaluator, Decision, EvaluationInput, TimeBasedEvaluator,
};
use xrpl_market_orchestrator::storage::{
    EscrowRecord, InMemoryRegistry, Registry, RegistryError, SettlementState, Status,
};
use xrpl_market_orchestrator::xrpl::{
    EscrowCancelExecutor, EscrowCancelInput, EscrowFinishExecutor, EscrowFinishInput, LedgerEvent,
    LedgerListener,
};

/// Offset between the Unix epoch and the Ripple epoch (2000-01-01T00:00:00Z).
const RIPPLE_EPOCH_OFFSET: i64 = 946_684_800;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse()?))
        .init();

    let config = Config::from_env().map_err(|e| anyhow::anyhow!("config: {}", e))?;
    tracing::info!(
        "config loaded ws_url={} settlement_pool={} token_issuer={:?} confirmation_depth={}",
        config.xrpl_ws_url,
        config.xrpl_platform_pool_address,
        config.xrpl_token_issuer,
        config.confirmation_depth,
    );

    let registry = Arc::new(InMemoryRegistry::new());
    let (listener, mut event_rx) =
        LedgerListener::new(&config.xrpl_ws_url, config.confirmation_depth);

    let evaluator = TimeBasedEvaluator::new();
    let finish_executor =
        EscrowFinishExecutor::new(registry.clone(), config.xrpl_relayer_seed.clone());
    let cancel_executor =
        EscrowCancelExecutor::new(registry.clone(), config.xrpl_relayer_seed.clone());

    let registry_for_loop = registry.clone();
    tokio::spawn(async move {
        while let Ok(event) = event_rx.recv().await {
            if let Err(e) = handle_event(
                event,
                &registry_for_loop,
                &evaluator,
                &finish_executor,
                &cancel_executor,
            )
            .await
            {
                tracing::warn!("event handling failed: {}", e);
            }
        }
    });

    tracing::info!("engine started; ledger listener and event loop running");
    listener.run().await;
    Ok(())
}

/// Route a single ledger event through the registry, evaluator, and executors.
async fn handle_event(
    event: LedgerEvent,
    registry: &Arc<InMemoryRegistry>,
    evaluator: &TimeBasedEvaluator,
    finish_executor: &EscrowFinishExecutor,
    cancel_executor: &EscrowCancelExecutor,
) -> anyhow::Result<()> {
    match event {
        LedgerEvent::EscrowCreateConfirmed(payload) => {
            let record = payload.to_escrow_record("fulfillment_ref");
            let escrow_id = record.escrow_id.clone();
            match registry.insert(record).await {
                Ok(()) => {}
                // Re-delivery of an already-indexed EscrowCreate is a no-op (idempotent).
                Err(RegistryError::Duplicate(_)) => return Ok(()),
                Err(e) => return Err(e.into()),
            }
            // Evaluate on confirmation. In production this also runs on a schedule
            // and on external-data updates (see docs/offchain-engine.md, Flow step 2).
            evaluate_and_settle(
                registry,
                evaluator,
                finish_executor,
                cancel_executor,
                &escrow_id,
            )
            .await?;
        }
        // Ledger reflects a finish/cancel (ours, or one submitted out of band).
        // Reconcile idempotently so a restart or external action converges.
        LedgerEvent::EscrowFinishConfirmed(p) => {
            reconcile_terminal(
                registry,
                &p.owner,
                p.sequence,
                Status::Released,
                SettlementState::Finished,
                &p.tx_hash,
                "EscrowFinishConfirmed",
            )
            .await?;
        }
        LedgerEvent::EscrowCancelConfirmed(p) => {
            reconcile_terminal(
                registry,
                &p.owner,
                p.sequence,
                Status::Cancelled,
                SettlementState::Cancelled,
                &p.tx_hash,
                "EscrowCancelConfirmed",
            )
            .await?;
        }
        LedgerEvent::LedgerReorg {
            from_index,
            to_index,
        } => {
            tracing::warn!(
                "LedgerReorg {}->{}: affected escrows require reorg review",
                from_index,
                to_index
            );
        }
    }
    Ok(())
}

/// Evaluate one escrow and, on a `release`/`cancel` decision, queue and submit
/// the corresponding settlement transaction through the executor (which is
/// idempotent). `hold` leaves the escrow LOCKED for re-evaluation.
async fn evaluate_and_settle(
    registry: &Arc<InMemoryRegistry>,
    evaluator: &TimeBasedEvaluator,
    finish_executor: &EscrowFinishExecutor,
    cancel_executor: &EscrowCancelExecutor,
    escrow_id: &str,
) -> anyhow::Result<()> {
    let Some(record) = registry.get_by_id(escrow_id).await? else {
        return Ok(());
    };

    let input = EvaluationInput {
        escrow_id: escrow_id.to_string(),
        registry_snapshot: record_snapshot(&record),
        external_data_ref: "time:ripple_epoch".to_string(),
        external_data_value: serde_json::json!(current_ripple_epoch()),
    };
    let output = evaluator.evaluate(input).await;
    tracing::info!(
        "evaluation escrow_id={} decision={:?} reason={}",
        escrow_id,
        output.decision,
        output.reason
    );

    let owner = record.source_account.clone();
    let sequence = record.sequence();
    match output.decision {
        Decision::Release => {
            registry.transition_to_queued_finish(escrow_id).await?;
            let tx = finish_executor
                .execute(EscrowFinishInput {
                    owner,
                    offer_sequence: sequence,
                    condition: record.condition.clone(),
                    // Placeholder: the settlement service supplies the matching preimage.
                    fulfillment: record.condition_reference.clone(),
                })
                .await?;
            tracing::info!("escrow released escrow_id={} finish_tx={}", escrow_id, tx);
        }
        Decision::Cancel => {
            registry.transition_to_queued_cancel(escrow_id).await?;
            let tx = cancel_executor
                .execute(EscrowCancelInput {
                    owner,
                    offer_sequence: sequence,
                })
                .await?;
            tracing::info!("escrow cancelled escrow_id={} cancel_tx={}", escrow_id, tx);
        }
        Decision::Hold => {
            registry
                .transition_status(
                    escrow_id,
                    Status::Locked,
                    Some(SettlementState::Hold),
                    None,
                    "ConditionEvaluator output=hold",
                )
                .await?;
        }
    }
    Ok(())
}

/// Idempotently move an escrow to a terminal state in response to a confirmed
/// ledger transaction. No-op if it is already in the target state.
async fn reconcile_terminal(
    registry: &Arc<InMemoryRegistry>,
    owner: &str,
    sequence: u32,
    status: Status,
    settlement: SettlementState,
    tx_hash: &str,
    trigger: &str,
) -> anyhow::Result<()> {
    if let Some(record) = registry.get_by_owner_sequence(owner, sequence).await? {
        if record.status == status {
            return Ok(());
        }
        registry
            .transition_status(
                &record.escrow_id,
                status,
                Some(settlement),
                Some(tx_hash),
                trigger,
            )
            .await?;
    }
    Ok(())
}

/// Project an escrow record into the JSON map the evaluator consumes.
fn record_snapshot(record: &EscrowRecord) -> HashMap<String, serde_json::Value> {
    match serde_json::to_value(record) {
        Ok(serde_json::Value::Object(map)) => map.into_iter().collect(),
        _ => HashMap::new(),
    }
}

/// Current time as a Ripple epoch. Supplied by the driver so the evaluator
/// itself stays clock-free and deterministic.
fn current_ripple_epoch() -> u64 {
    (Utc::now().timestamp() - RIPPLE_EPOCH_OFFSET).max(0) as u64
}
