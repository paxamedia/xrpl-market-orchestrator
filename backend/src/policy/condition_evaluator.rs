//! Deterministic policy engine. Input → external data reference. Output → release / cancel / hold.
//! Per docs/condition-evaluator.md. Generic; no domain-specific language.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Evaluation decision per spec.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Decision {
    Release,
    Cancel,
    Hold,
}

/// Input to the ConditionEvaluator.
#[derive(Debug, Clone)]
pub struct EvaluationInput {
    pub escrow_id: String,
    pub registry_snapshot: HashMap<String, serde_json::Value>,
    pub external_data_ref: String,
    pub external_data_value: serde_json::Value,
}

/// Output from the ConditionEvaluator. Deterministic given same inputs.
#[derive(Debug, Clone)]
pub struct EvaluationOutput {
    pub decision: Decision,
    pub reason: String,
}

/// Trait for pluggable evaluation policies. Implementations must be deterministic.
#[async_trait::async_trait]
pub trait ConditionEvaluator: Send + Sync {
    async fn evaluate(&self, input: EvaluationInput) -> EvaluationOutput;
}
