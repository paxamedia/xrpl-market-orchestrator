//! EscrowCreate parameter preparation. Participant signs and submits to XRPL.
//! Per docs/escrow-lifecycle.md Step 1.

use serde::{Deserialize, Serialize};

/// Parameters for EscrowCreate. Engine prepares; participant signs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EscrowCreateParams {
    pub amount: String,
    pub destination: String,
    pub condition: String,
    pub cancel_after: u32,
    pub finish_after: Option<u32>,
}

impl EscrowCreateParams {
    pub fn new(
        amount: impl Into<String>,
        destination: impl Into<String>,
        condition: impl Into<String>,
        cancel_after: u32,
        finish_after: Option<u32>,
    ) -> Self {
        Self {
            amount: amount.into(),
            destination: destination.into(),
            condition: condition.into(),
            cancel_after,
            finish_after,
        }
    }
}
