//! Scaffold for `src/forecast-tool/predictions.ts`.

const SOURCE: &str = "src/forecast-tool/predictions.ts";

/// ```typescript
/// parse(text: string)
/// ```
pub fn parse(_text_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "parse")
}

/// ```typescript
/// callback_21_54({ kind })
/// ```
pub fn parse_callback_21_54(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_21_54")
}

/// ```typescript
/// runtimeInput(path: string)
/// ```
pub fn runtime_input(_path_1: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "runtimeInput")
}

/// ```typescript
/// callback_31_45([file])
/// ```
pub fn runtime_input_callback_31_45(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_31_45")
}

/// ```typescript
/// isPredictionInput(path: string): boolean
/// ```
pub fn is_prediction_input(_path_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isPredictionInput")
}

/// ```typescript
/// readPredictionInputs(text: string, path: string): Reference[] | undefined
/// ```
pub fn read_prediction_inputs(
    _text_1: &str,
    _path_2: &str,
) -> crate::StubResult<Option<Vec<serde_json::Value>>> {
    crate::stub(SOURCE, "readPredictionInputs")
}

/// ```typescript
/// callback_40_33({ value, line })
/// ```
pub fn read_prediction_inputs_callback_40_33(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_40_33")
}

/// ```typescript
/// browserPrediction(data: readonly BrowserPrediction[], purl: string, version: string, today: string): ForecastPrediction | undefined
/// ```
pub fn browser_prediction(
    _data_1: &[serde_json::Value],
    _purl_2: &str,
    _version_3: &str,
    _today_4: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "browserPrediction")
}

/// ```typescript
/// callback_55_27({ identity, lineVers })
/// ```
pub fn browser_prediction_callback_55_27(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_55_27")
}

/// ```typescript
/// callback_56_62(range)
/// ```
pub fn browser_prediction_callback_56_62(
    _range_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_56_62")
}
