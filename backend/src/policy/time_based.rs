//! Default deterministic policy: time-based release / cancel / hold.
//!
//! This is the reference [`ConditionEvaluator`] shipped with the engine. It
//! derives a decision purely from the time thresholds carried in the registry
//! snapshot (`finish_after`, `cancel_after`) and a supplied "now" value
//! (a Ripple epoch passed as `external_data_value`). It never reads the system
//! clock, so its output is reproducible — see docs/condition-evaluator.md
//! ("Time-based" example) and the determinism contract.
//!
//! Operators replace or compose this with oracle- or manual-based policies; the
//! engine only requires the [`ConditionEvaluator`] contract.

use super::condition_evaluator::{ConditionEvaluator, Decision, EvaluationInput, EvaluationOutput};

/// Time-threshold policy.
///
/// Semantics, evaluated against `now` (Ripple epoch):
/// - `cancel`  when `now > cancel_after`
/// - `release` when `finish_after` is set and `finish_after <= now <= cancel_after`
/// - `hold`    otherwise (including missing/invalid time inputs — fail safe)
#[derive(Debug, Clone, Copy, Default)]
pub struct TimeBasedEvaluator;

impl TimeBasedEvaluator {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait::async_trait]
impl ConditionEvaluator for TimeBasedEvaluator {
    async fn evaluate(&self, input: EvaluationInput) -> EvaluationOutput {
        let now = input.external_data_value.as_u64();
        let finish_after = input
            .registry_snapshot
            .get("finish_after")
            .and_then(serde_json::Value::as_u64);
        let cancel_after = input
            .registry_snapshot
            .get("cancel_after")
            .and_then(serde_json::Value::as_u64);

        let decision = match (now, cancel_after) {
            (Some(now), Some(cancel_after)) => {
                if now > cancel_after {
                    Decision::Cancel
                } else if finish_after.is_some_and(|fa| now >= fa) {
                    Decision::Release
                } else {
                    Decision::Hold
                }
            }
            // Missing or non-numeric time inputs: never act on incomplete data.
            _ => Decision::Hold,
        };

        let reason = format!(
            "time-based: escrow_id={} ref={} now={:?} finish_after={:?} cancel_after={:?} -> {:?}",
            input.escrow_id, input.external_data_ref, now, finish_after, cancel_after, decision
        );

        EvaluationOutput { decision, reason }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn snapshot(
        finish_after: Option<u64>,
        cancel_after: u64,
    ) -> HashMap<String, serde_json::Value> {
        let mut m = HashMap::new();
        m.insert(
            "finish_after".to_string(),
            match finish_after {
                Some(v) => serde_json::json!(v),
                None => serde_json::Value::Null,
            },
        );
        m.insert("cancel_after".to_string(), serde_json::json!(cancel_after));
        m
    }

    fn input(now: u64, finish_after: Option<u64>, cancel_after: u64) -> EvaluationInput {
        EvaluationInput {
            escrow_id: "ABC:1".to_string(),
            registry_snapshot: snapshot(finish_after, cancel_after),
            external_data_ref: "time:ripple_epoch".to_string(),
            external_data_value: serde_json::json!(now),
        }
    }

    #[tokio::test]
    async fn holds_before_finish_after() {
        let out = TimeBasedEvaluator::new()
            .evaluate(input(100, Some(200), 300))
            .await;
        assert_eq!(out.decision, Decision::Hold);
    }

    #[tokio::test]
    async fn releases_within_window() {
        let out = TimeBasedEvaluator::new()
            .evaluate(input(250, Some(200), 300))
            .await;
        assert_eq!(out.decision, Decision::Release);
    }

    #[tokio::test]
    async fn releases_exactly_at_finish_after() {
        let out = TimeBasedEvaluator::new()
            .evaluate(input(200, Some(200), 300))
            .await;
        assert_eq!(out.decision, Decision::Release);
    }

    #[tokio::test]
    async fn cancels_after_cancel_after() {
        let out = TimeBasedEvaluator::new()
            .evaluate(input(301, Some(200), 300))
            .await;
        assert_eq!(out.decision, Decision::Cancel);
    }

    #[tokio::test]
    async fn holds_when_no_finish_after_before_cancel() {
        let out = TimeBasedEvaluator::new()
            .evaluate(input(250, None, 300))
            .await;
        assert_eq!(out.decision, Decision::Hold);
    }

    #[tokio::test]
    async fn holds_on_missing_time_value() {
        let mut i = input(0, Some(200), 300);
        i.external_data_value = serde_json::Value::Null;
        let out = TimeBasedEvaluator::new().evaluate(i).await;
        assert_eq!(out.decision, Decision::Hold);
    }

    #[tokio::test]
    async fn deterministic_for_same_input() {
        let a = TimeBasedEvaluator::new()
            .evaluate(input(250, Some(200), 300))
            .await;
        let b = TimeBasedEvaluator::new()
            .evaluate(input(250, Some(200), 300))
            .await;
        assert_eq!(a.decision, b.decision);
        assert_eq!(a.reason, b.reason);
    }
}
