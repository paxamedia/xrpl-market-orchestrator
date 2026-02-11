//! xrpl-market-orchestrator. Off-chain engine that coordinates XRPL escrows.
//! Per docs/architecture.md, docs/offchain-engine.md.

use std::sync::Arc;
use tracing_subscriber::EnvFilter;
use xrpl_market_orchestrator::config::Config;
use xrpl_market_orchestrator::storage::{InMemoryRegistry, Registry};
use xrpl_market_orchestrator::xrpl::{
    EscrowCancelExecutor, EscrowFinishExecutor, LedgerEvent, LedgerListener,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse()?))
        .init();

    let config = Config::from_env().map_err(|e| anyhow::anyhow!("config: {}", e))?;

    let registry = Arc::new(InMemoryRegistry::new());
    let (listener, mut event_rx) =
        LedgerListener::new(&config.xrpl_ws_url, config.confirmation_depth);

    let _finish_executor =
        EscrowFinishExecutor::new(registry.clone(), config.xrpl_relayer_seed.clone());
    let _cancel_executor = EscrowCancelExecutor::new(registry.clone(), config.xrpl_relayer_seed);

    tokio::spawn(async move {
        while let Ok(event) = event_rx.recv().await {
            match event {
                LedgerEvent::EscrowCreateConfirmed(p) => {
                    let record = p.to_escrow_record("fulfillment_ref");
                    if let Err(e) = registry.insert(record).await {
                        tracing::warn!("registry insert failed: {}", e);
                    }
                }
                LedgerEvent::EscrowFinishConfirmed(p) => {
                    if let Ok(Some(r)) = registry.get_by_owner_sequence(&p.owner, p.sequence).await {
                        let _ = registry
                            .transition_status(
                                &r.escrow_id,
                                xrpl_market_orchestrator::storage::Status::Released,
                                Some(xrpl_market_orchestrator::storage::SettlementState::Finished),
                                Some(&p.tx_hash),
                                "EscrowFinishConfirmed",
                            )
                            .await;
                    }
                }
                LedgerEvent::EscrowCancelConfirmed(p) => {
                    if let Ok(Some(r)) = registry.get_by_owner_sequence(&p.owner, p.sequence).await
                    {
                        let _ = registry
                            .transition_status(
                                &r.escrow_id,
                                xrpl_market_orchestrator::storage::Status::Cancelled,
                                Some(xrpl_market_orchestrator::storage::SettlementState::Cancelled),
                                Some(&p.tx_hash),
                                "EscrowCancelConfirmed",
                            )
                            .await;
                    }
                }
                LedgerEvent::LedgerReorg { .. } => {
                    tracing::warn!("LedgerReorg received; manual review required");
                }
            }
        }
    });

    tracing::info!("engine started; ledger listener and event loop running");
    listener.run().await;
    Ok(())
}
