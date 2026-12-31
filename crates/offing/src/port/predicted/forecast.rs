//! Scaffold for `src/predicted/forecast.ts`.

const SOURCE: &str = "src/predicted/forecast.ts";

/// ```typescript
/// declaredVersion(pin: RuntimePin): string | undefined
/// ```
pub fn declared_version(_pin_1: &serde_json::Value) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "declaredVersion")
}

/// ```typescript
/// runtimePredictions(collector: DriftCollector, root: string, today: string): Promise<RuntimePrediction[]>
/// ```
pub fn runtime_predictions(
    _collector_1: &serde_json::Value,
    _root_2: &str,
    _today_3: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "runtimePredictions")
}

/// ```typescript
/// callback_31_31({ dataVersion })
/// ```
pub fn runtime_predictions_callback_31_31(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_31_31")
}

/// ```typescript
/// repositoryPredictionEvidence(root: string, today: string): Promise<RuntimePrediction[]>
/// ```
pub fn repository_prediction_evidence(
    _root_1: &str,
    _today_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "repositoryPredictionEvidence")
}

/// ```typescript
/// callback_53_53(collector)
/// ```
pub fn repository_prediction_evidence_callback_53_53(
    _collector_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_53_53")
}

/// ```typescript
/// repositoryPredictions(root: string, today: string): Promise<ForecastPrediction[]>
/// ```
pub fn repository_predictions(
    _root_1: &str,
    _today_2: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "repositoryPredictions")
}

/// ```typescript
/// callback_59_29({ estimate })
/// ```
pub fn repository_predictions_callback_59_29(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_59_29")
}

/// ```typescript
/// callback_60_36(prediction)
/// ```
pub fn repository_predictions_callback_60_36(
    _prediction_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_60_36")
}

/// ```typescript
/// callback_61_5(left, right)
/// ```
pub fn repository_predictions_callback_61_5(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_61_5")
}
