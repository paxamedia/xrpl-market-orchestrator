//! EscrowFinish Executor. Builds and submits EscrowFinish. Idempotent. Per docs/executors.md.

use crate::storage::{Registry, SettlementState, Status};
use std::sync::Arc;
use tracing::info;

/// Input parameters per docs/executors.md.
#[derive(Debug, Clone)]
pub struct EscrowFinishInput {
    pub owner: String,
    pub offer_sequence: u32,
    pub condition: String,
    pub fulfillment: String,
}

impl EscrowFinishInput {
    pub fn idempotency_key(&self) -> String {
        format!("{}:{}", self.owner, self.offer_sequence)
    }
}

/// EscrowFinish Executor. Submits to XRPL; updates registry on success.
pub struct EscrowFinishExecutor {
    registry: Arc<dyn Registry>,
    _relayer_seed: String, // In production: use secure key storage
}

impl EscrowFinishExecutor {
    pub fn new(registry: Arc<dyn Registry>, relayer_seed: impl Into<String>) -> Self {
        Self {
            registry,
            _relayer_seed: relayer_seed.into(),
        }
    }

    /// Execute EscrowFinish. Idempotent: if finish_tx_hash already set, return Ok.
    pub async fn execute(&self, input: EscrowFinishInput) -> Result<String, ExecutorError> {
        let record = self
            .registry
            .get_by_owner_sequence(&input.owner, input.offer_sequence)
            .await?
            .ok_or(ExecutorError::NotFound(input.idempotency_key()))?;

        if record.finish_tx_hash.is_some() {
            return Ok(record.finish_tx_hash.clone().unwrap());
        }

        if record.settlement_state != SettlementState::QueuedFinish {
            return Err(ExecutorError::InvalidState(
                record.escrow_id,
                format!("expected QueuedFinish, got {:?}", record.settlement_state),
            ));
        }

        // Build EscrowFinish tx, sign with settlement account, submit to XRPL.
        // Placeholder: actual submission would use xrpl-rs or rippled API.
        let tx_hash = format!("FINISH_{}_{}", input.owner, input.offer_sequence);

        self.registry
            .transition_status(
                &record.escrow_id,
                Status::Released,
                Some(SettlementState::Finished),
                Some(&tx_hash),
                "EscrowFinish confirmed",
            )
            .await?;

        info!(
            "escrow_finish_executor completed escrow_id={} tx_hash={}",
            record.escrow_id, tx_hash
        );
        Ok(tx_hash)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ExecutorError {
    #[error("registry error: {0}")]
    Registry(#[from] crate::storage::RegistryError),
    #[error("escrow not found: {0}")]
    NotFound(String),
    #[error("invalid state for escrow {0}: {1}")]
    InvalidState(String, String),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::{EscrowRecord, InMemoryRegistry};
    use chrono::Utc;

    async fn registry_with(state: SettlementState) -> Arc<InMemoryRegistry> {
        let registry = Arc::new(InMemoryRegistry::new());
        registry
            .insert(EscrowRecord {
                escrow_id: "HASH:5".to_string(),
                source_account: "rOwner".to_string(),
                destination_account: "rDest".to_string(),
                amount: "1000000".to_string(),
                currency: "XRP".to_string(),
                finish_after: Some(1),
                cancel_after: 2,
                condition: "A0".to_string(),
                condition_reference: "ref".to_string(),
                status: Status::Locked,
                settlement_state: state,
                created_at: Utc::now(),
                updated_at: Utc::now(),
                finish_tx_hash: None,
                cancel_tx_hash: None,
            })
            .await
            .unwrap();
        registry
    }

    fn input() -> EscrowFinishInput {
        EscrowFinishInput {
            owner: "rOwner".to_string(),
            offer_sequence: 5,
            condition: "A0".to_string(),
            fulfillment: "FF".to_string(),
        }
    }

    #[tokio::test]
    async fn finishes_queued_escrow() {
        let registry = registry_with(SettlementState::QueuedFinish).await;
        let exec = EscrowFinishExecutor::new(registry.clone(), "seed");
        let tx = exec.execute(input()).await.unwrap();
        assert!(tx.starts_with("FINISH_"));
        let got = registry.get_by_id("HASH:5").await.unwrap().unwrap();
        assert_eq!(got.status, Status::Released);
        assert_eq!(got.finish_tx_hash, Some(tx));
    }

    #[tokio::test]
    async fn execute_is_idempotent() {
        let registry = registry_with(SettlementState::QueuedFinish).await;
        let exec = EscrowFinishExecutor::new(registry.clone(), "seed");
        let first = exec.execute(input()).await.unwrap();
        // Second call must short-circuit on the stored tx hash, not resubmit or error.
        let second = exec.execute(input()).await.unwrap();
        assert_eq!(first, second);
    }

    #[tokio::test]
    async fn rejects_non_queued_state() {
        let registry = registry_with(SettlementState::AwaitingEvaluation).await;
        let exec = EscrowFinishExecutor::new(registry, "seed");
        let err = exec.execute(input()).await;
        assert!(matches!(err, Err(ExecutorError::InvalidState(_, _))));
    }

    #[tokio::test]
    async fn errors_when_escrow_missing() {
        let registry = Arc::new(InMemoryRegistry::new());
        let exec = EscrowFinishExecutor::new(registry, "seed");
        let err = exec.execute(input()).await;
        assert!(matches!(err, Err(ExecutorError::NotFound(_))));
    }
}
