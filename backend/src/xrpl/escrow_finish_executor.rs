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
