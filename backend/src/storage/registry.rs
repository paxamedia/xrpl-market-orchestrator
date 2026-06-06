//! Off-chain escrow registry. Schema and state machine per docs/escrow-registry.md.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::info;

/// Escrow status per registry spec.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status {
    Pending,
    Locked,
    Released,
    Cancelled,
    Expired,
    PendingReorgReview,
    Invalid,
}

/// Settlement state per registry spec.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SettlementState {
    AwaitingEvaluation,
    Hold,
    QueuedFinish,
    QueuedCancel,
    Finished,
    Cancelled,
}

/// Escrow record. Schema per docs/escrow-registry.md.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EscrowRecord {
    pub escrow_id: String,
    pub source_account: String,
    pub destination_account: String,
    pub amount: String,
    pub currency: String,
    pub finish_after: Option<u32>,
    pub cancel_after: u32,
    pub condition: String,
    pub condition_reference: String,
    pub status: Status,
    pub settlement_state: SettlementState,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub finish_tx_hash: Option<String>,
    pub cancel_tx_hash: Option<String>,
}

impl EscrowRecord {
    pub fn idempotency_key(&self) -> String {
        format!("{}:{}", self.source_account, self.sequence_from_id())
    }

    /// Sequence number parsed from `escrow_id` (`{tx_hash}:{sequence}`).
    /// Returns `0` when the id is malformed.
    pub fn sequence(&self) -> u32 {
        self.sequence_from_id().parse().unwrap_or(0)
    }

    fn sequence_from_id(&self) -> &str {
        self.escrow_id.split(':').nth(1).unwrap_or("")
    }
}

/// Registry interface. Implementations must enforce idempotency and auditable transitions.
#[async_trait::async_trait]
pub trait Registry: Send + Sync {
    async fn insert(&self, record: EscrowRecord) -> Result<(), RegistryError>;
    async fn get_by_id(&self, escrow_id: &str) -> Result<Option<EscrowRecord>, RegistryError>;
    async fn get_by_owner_sequence(
        &self,
        owner: &str,
        sequence: u32,
    ) -> Result<Option<EscrowRecord>, RegistryError>;
    async fn transition_status(
        &self,
        escrow_id: &str,
        new_status: Status,
        new_settlement_state: Option<SettlementState>,
        tx_hash: Option<&str>,
        trigger: &str,
    ) -> Result<(), RegistryError>;
    async fn transition_to_queued_finish(&self, escrow_id: &str) -> Result<(), RegistryError>;
    async fn transition_to_queued_cancel(&self, escrow_id: &str) -> Result<(), RegistryError>;
}

#[derive(Debug, thiserror::Error)]
pub enum RegistryError {
    #[error("escrow not found: {0}")]
    NotFound(String),
    #[error("invalid transition: {0}")]
    InvalidTransition(String),
    #[error("duplicate escrow (idempotent): {0}")]
    Duplicate(String),
}

/// In-memory registry implementation. Production: use SQLite/PostgreSQL.
#[derive(Clone)]
pub struct InMemoryRegistry {
    by_id: Arc<RwLock<HashMap<String, EscrowRecord>>>,
    by_owner_sequence: Arc<RwLock<HashMap<String, EscrowRecord>>>,
}

impl InMemoryRegistry {
    pub fn new() -> Self {
        Self {
            by_id: Arc::new(RwLock::new(HashMap::new())),
            by_owner_sequence: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    fn owner_sequence_key(owner: &str, sequence: u32) -> String {
        format!("{}:{}", owner, sequence)
    }
}

impl Default for InMemoryRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl Registry for InMemoryRegistry {
    async fn insert(&self, record: EscrowRecord) -> Result<(), RegistryError> {
        let key = Self::owner_sequence_key(&record.source_account, record.sequence());
        let mut by_id = self.by_id.write().await;
        let mut by_os = self.by_owner_sequence.write().await;
        if by_id.contains_key(&record.escrow_id) {
            return Err(RegistryError::Duplicate(record.escrow_id.clone()));
        }
        let escrow_id = record.escrow_id.clone();
        by_id.insert(escrow_id.clone(), record.clone());
        by_os.insert(key, record);
        info!("registry insert escrow_id={}", escrow_id);
        Ok(())
    }

    async fn get_by_id(&self, escrow_id: &str) -> Result<Option<EscrowRecord>, RegistryError> {
        let by_id = self.by_id.read().await;
        Ok(by_id.get(escrow_id).cloned())
    }

    async fn get_by_owner_sequence(
        &self,
        owner: &str,
        sequence: u32,
    ) -> Result<Option<EscrowRecord>, RegistryError> {
        let by_os = self.by_owner_sequence.read().await;
        let key = Self::owner_sequence_key(owner, sequence);
        Ok(by_os.get(&key).cloned())
    }

    async fn transition_status(
        &self,
        escrow_id: &str,
        new_status: Status,
        new_settlement_state: Option<SettlementState>,
        tx_hash: Option<&str>,
        trigger: &str,
    ) -> Result<(), RegistryError> {
        let mut by_id = self.by_id.write().await;
        let mut by_os = self.by_owner_sequence.write().await;
        let record = by_id
            .get_mut(escrow_id)
            .ok_or_else(|| RegistryError::NotFound(escrow_id.to_string()))?;
        let prev = format!("{:?}", record.status);
        record.status = new_status;
        if let Some(ss) = new_settlement_state {
            record.settlement_state = ss;
        }
        record.updated_at = Utc::now();
        if let Some(h) = tx_hash {
            if new_status == Status::Released {
                record.finish_tx_hash = Some(h.to_string());
            } else if new_status == Status::Cancelled {
                record.cancel_tx_hash = Some(h.to_string());
            }
        }
        // Keep the secondary (owner, sequence) index byte-for-byte consistent with
        // the primary index — including tx hashes — so lookups via either path agree.
        // Executor idempotency depends on this (it reads finish/cancel_tx_hash here).
        let key = record.idempotency_key();
        let snapshot = record.clone();
        if by_os.contains_key(&key) {
            by_os.insert(key, snapshot);
        }
        info!(
            "registry transition escrow_id={} prev={} new={:?} trigger={}",
            escrow_id, prev, new_status, trigger
        );
        Ok(())
    }

    async fn transition_to_queued_finish(&self, escrow_id: &str) -> Result<(), RegistryError> {
        self.transition_status(
            escrow_id,
            Status::Locked,
            Some(SettlementState::QueuedFinish),
            None,
            "ConditionEvaluator output=release",
        )
        .await
    }

    async fn transition_to_queued_cancel(&self, escrow_id: &str) -> Result<(), RegistryError> {
        self.transition_status(
            escrow_id,
            Status::Locked,
            Some(SettlementState::QueuedCancel),
            None,
            "ConditionEvaluator output=cancel",
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn sample_record(escrow_id: &str, source: &str) -> EscrowRecord {
        EscrowRecord {
            escrow_id: escrow_id.to_string(),
            source_account: source.to_string(),
            destination_account: "rDest".to_string(),
            amount: "1000000".to_string(),
            currency: "XRP".to_string(),
            finish_after: Some(75000000),
            cancel_after: 75000100,
            condition: "A0".to_string(),
            condition_reference: "ref".to_string(),
            status: Status::Locked,
            settlement_state: SettlementState::AwaitingEvaluation,
            created_at: Utc::now(),
            updated_at: Utc::now(),
            finish_tx_hash: None,
            cancel_tx_hash: None,
        }
    }

    #[tokio::test]
    async fn test_registry_insert_and_get() {
        let registry = InMemoryRegistry::new();
        registry
            .insert(sample_record("ABC123:12345", "rOwner"))
            .await
            .unwrap();
        let got = registry.get_by_id("ABC123:12345").await.unwrap();
        assert!(got.is_some());
        assert_eq!(got.unwrap().status, Status::Locked);
    }

    #[tokio::test]
    async fn test_registry_idempotency() {
        let registry = InMemoryRegistry::new();
        let record = sample_record("XYZ:1", "rA");
        registry.insert(record.clone()).await.unwrap();
        let err = registry.insert(record).await;
        assert!(matches!(err, Err(RegistryError::Duplicate(_))));
    }

    #[tokio::test]
    async fn test_registry_lookup_by_owner_sequence() {
        let registry = InMemoryRegistry::new();
        registry
            .insert(sample_record("HASH:42", "rOwner"))
            .await
            .unwrap();
        let got = registry.get_by_owner_sequence("rOwner", 42).await.unwrap();
        assert_eq!(got.unwrap().escrow_id, "HASH:42");
    }

    #[tokio::test]
    async fn test_registry_transition_to_released_records_tx_hash() {
        let registry = InMemoryRegistry::new();
        registry
            .insert(sample_record("HASH:7", "rOwner"))
            .await
            .unwrap();
        registry
            .transition_status(
                "HASH:7",
                Status::Released,
                Some(SettlementState::Finished),
                Some("FINISH_TX"),
                "test",
            )
            .await
            .unwrap();
        let got = registry.get_by_id("HASH:7").await.unwrap().unwrap();
        assert_eq!(got.status, Status::Released);
        assert_eq!(got.finish_tx_hash.as_deref(), Some("FINISH_TX"));
        // The secondary (owner, sequence) index reflects the new status too.
        let by_os = registry
            .get_by_owner_sequence("rOwner", 7)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(by_os.status, Status::Released);
    }
}
