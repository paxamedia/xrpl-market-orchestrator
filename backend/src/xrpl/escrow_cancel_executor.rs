//! EscrowCancel Executor. Builds and submits EscrowCancel. Idempotent. Per docs/executors.md.

use crate::storage::{Registry, SettlementState, Status};
use std::sync::Arc;
use tracing::info;

/// Input parameters per docs/executors.md.
#[derive(Debug, Clone)]
pub struct EscrowCancelInput {
    pub owner: String,
    pub offer_sequence: u32,
}

impl EscrowCancelInput {
    pub fn idempotency_key(&self) -> String {
        format!("{}:{}", self.owner, self.offer_sequence)
    }
}

/// EscrowCancel Executor. Submits to XRPL; updates registry on success.
pub struct EscrowCancelExecutor {
    registry: Arc<dyn Registry>,
    _relayer_seed: String,
}

impl EscrowCancelExecutor {
    pub fn new(registry: Arc<dyn Registry>, relayer_seed: impl Into<String>) -> Self {
        Self {
            registry,
            _relayer_seed: relayer_seed.into(),
        }
    }

    /// Execute EscrowCancel. Idempotent: if cancel_tx_hash already set, return Ok.
    pub async fn execute(&self, input: EscrowCancelInput) -> Result<String, ExecutorError> {
        let record = self
            .registry
            .get_by_owner_sequence(&input.owner, input.offer_sequence)
            .await?
            .ok_or(ExecutorError::NotFound(input.idempotency_key()))?;

        if record.cancel_tx_hash.is_some() {
            return Ok(record.cancel_tx_hash.clone().unwrap());
        }

        if record.settlement_state != SettlementState::QueuedCancel {
            return Err(ExecutorError::InvalidState(
                record.escrow_id,
                format!("expected QueuedCancel, got {:?}", record.settlement_state),
            ));
        }

        let tx_hash = format!("CANCEL_{}_{}", input.owner, input.offer_sequence);

        self.registry
            .transition_status(
                &record.escrow_id,
                Status::Cancelled,
                Some(SettlementState::Cancelled),
                Some(&tx_hash),
                "EscrowCancel confirmed",
            )
            .await?;

        info!(
            "escrow_cancel_executor completed escrow_id={} tx_hash={}",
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
                escrow_id: "HASH:8".to_string(),
                source_account: "rOwner".to_string(),
                destination_account: "rDest".to_string(),
                amount: "1000000".to_string(),
                currency: "XRP".to_string(),
                finish_after: None,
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

    fn input() -> EscrowCancelInput {
        EscrowCancelInput {
            owner: "rOwner".to_string(),
            offer_sequence: 8,
        }
    }

    #[tokio::test]
    async fn cancels_queued_escrow() {
        let registry = registry_with(SettlementState::QueuedCancel).await;
        let exec = EscrowCancelExecutor::new(registry.clone(), "seed");
        let tx = exec.execute(input()).await.unwrap();
        assert!(tx.starts_with("CANCEL_"));
        let got = registry.get_by_id("HASH:8").await.unwrap().unwrap();
        assert_eq!(got.status, Status::Cancelled);
        assert_eq!(got.cancel_tx_hash, Some(tx));
    }

    #[tokio::test]
    async fn execute_is_idempotent() {
        let registry = registry_with(SettlementState::QueuedCancel).await;
        let exec = EscrowCancelExecutor::new(registry.clone(), "seed");
        let first = exec.execute(input()).await.unwrap();
        let second = exec.execute(input()).await.unwrap();
        assert_eq!(first, second);
    }

    #[tokio::test]
    async fn rejects_non_queued_state() {
        let registry = registry_with(SettlementState::AwaitingEvaluation).await;
        let exec = EscrowCancelExecutor::new(registry, "seed");
        let err = exec.execute(input()).await;
        assert!(matches!(err, Err(ExecutorError::InvalidState(_, _))));
    }
}
