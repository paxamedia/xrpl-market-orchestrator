//! Ledger Listener. WebSocket subscription to XRPL. Emits EscrowCreateConfirmed, etc.
//! Per docs/ledger-listener.md.

use crate::storage::{EscrowRecord, SettlementState, Status};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;
use tracing::info;

/// Internal events emitted by Ledger Listener, consumed by Registry.
#[derive(Debug, Clone)]
pub enum LedgerEvent {
    EscrowCreateConfirmed(EscrowCreateConfirmedPayload),
    EscrowFinishConfirmed(EscrowFinishCancelPayload),
    EscrowCancelConfirmed(EscrowFinishCancelPayload),
    LedgerReorg { from_index: u32, to_index: u32 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EscrowCreateConfirmedPayload {
    pub tx_hash: String,
    pub sequence: u32,
    pub owner: String,
    pub destination: String,
    pub amount: String,
    pub currency: String,
    pub finish_after: Option<u32>,
    pub cancel_after: u32,
    pub condition: String,
    pub ledger_index: u32,
}

impl EscrowCreateConfirmedPayload {
    pub fn to_escrow_record(&self, condition_reference: impl Into<String>) -> EscrowRecord {
        let escrow_id = format!("{}:{}", self.tx_hash, self.sequence);
        let now = Utc::now();
        EscrowRecord {
            escrow_id,
            source_account: self.owner.clone(),
            destination_account: self.destination.clone(),
            amount: self.amount.clone(),
            currency: self.currency.clone(),
            finish_after: self.finish_after,
            cancel_after: self.cancel_after,
            condition: self.condition.clone(),
            condition_reference: condition_reference.into(),
            status: Status::Locked,
            settlement_state: SettlementState::AwaitingEvaluation,
            created_at: now,
            updated_at: now,
            finish_tx_hash: None,
            cancel_tx_hash: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EscrowFinishCancelPayload {
    pub owner: String,
    pub sequence: u32,
    pub tx_hash: String,
    pub ledger_index: u32,
}

/// Ledger Listener. Subscribes to XRPL WebSocket; emits events to Registry.
/// Transport: WebSocket. Streams: ledger, transactions. Per docs/ledger-listener.md.
pub struct LedgerListener {
    ws_url: String,
    event_tx: broadcast::Sender<LedgerEvent>,
    confirmation_depth: u32,
}

impl LedgerListener {
    pub fn new(
        ws_url: impl Into<String>,
        confirmation_depth: u32,
    ) -> (Self, broadcast::Receiver<LedgerEvent>) {
        let (event_tx, event_rx) = broadcast::channel(256);
        (
            Self {
                ws_url: ws_url.into(),
                event_tx,
                confirmation_depth,
            },
            event_rx,
        )
    }

    /// Emit event. In production, this is driven by WebSocket subscription to XRPL.
    pub fn emit(&self, event: LedgerEvent) {
        let _ = self.event_tx.send(event);
    }

    /// Subscribe to events. Returns a receiver.
    pub fn subscribe(&self) -> broadcast::Receiver<LedgerEvent> {
        self.event_tx.subscribe()
    }

    /// Run the listener. Connects to XRPL WebSocket, subscribes to ledger + transactions,
    /// filters EscrowCreate/Finish/Cancel, emits events. Placeholder: actual WebSocket
    /// connection would go here. See xrpl-rs or similar for production.
    pub async fn run(&self) {
        info!(
            "ledger listener starting ws_url={} confirmation_depth={}",
            self.ws_url, self.confirmation_depth
        );
        // Placeholder: in production, connect to XRPL WebSocket, subscribe to
        // ledger + transactions streams, parse tx types, emit LedgerEvent.
        tokio::time::sleep(tokio::time::Duration::from_secs(86400)).await;
    }
}
