//! Scaffold for `src/release-gate/prediction.ts`.

const SOURCE: &str = "src/release-gate/prediction.ts";

/// ```typescript
/// callback_22_17(source)
/// ```
pub fn callback_22_17(_source_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_22_17")
}

/// ```typescript
/// object(value: unknown): value is Record<string, unknown>
/// ```
pub fn object(_value_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "object")
}

/// ```typescript
/// payloads(owner: Readonly<Record<string, unknown>>, format: SbomFamily): string[]
/// ```
pub fn payloads(
    _owner_1: &serde_json::Value,
    _format_2: &serde_json::Value,
) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "payloads")
}

/// ```typescript
/// callback_39_37(entry: unknown)
/// ```
pub fn payloads_callback_39_37(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_39_37")
}

/// ```typescript
/// callback_45_36(entry: unknown)
/// ```
pub fn payloads_callback_45_36(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_45_36")
}

/// ```typescript
/// fromEbb(prediction: EolPrediction, component: string, version: string): GatePrediction[]
/// ```
pub fn from_ebb(
    _prediction_1: &serde_json::Value,
    _component_2: &str,
    _version_3: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "fromEbb")
}

/// ```typescript
/// withinInterval({ date, interval }: GatePrediction): boolean
/// ```
pub fn within_interval(_binding_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "withinInterval")
}

/// ```typescript
/// componentPredictions(purl: string, version: string, owner: Readonly<Record<string, unknown>>, format: SbomFamily, predictions: readonly EolPrediction[]): GatePrediction[]
/// ```
pub fn component_predictions(
    _purl_1: &str,
    _version_2: &str,
    _owner_3: &serde_json::Value,
    _format_4: &serde_json::Value,
    _predictions_5: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "componentPredictions")
}

/// ```typescript
/// callback_86_39(prediction)
/// ```
pub fn component_predictions_callback_86_39(
    _prediction_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_86_39")
}

/// ```typescript
/// callback_88_25(payload)
/// ```
pub fn component_predictions_callback_88_25(
    _payload_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_88_25")
}
