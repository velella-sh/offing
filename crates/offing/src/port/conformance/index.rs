//! Port of `src/conformance/index.ts`.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::port::required::{CoreResult, JsError};
use crate::port::sdk::DETECTOR_API_VERSION;
use crate::types::DetectorFinding;

/// The detector API version conformance checks run against.
pub const CONFORMANCE_API_VERSION: &str = DETECTOR_API_VERSION;

/// A repository to scan and the findings a detector must return for it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConformanceFixture {
    pub name: String,
    pub root: String,
    pub expected_findings: Vec<DetectorFinding>,
}

/// The detector interface conformance checks drive.
pub trait ConformanceDetector {
    fn id(&self) -> &str;
    fn scan(&self, root: &str) -> CoreResult<Vec<DetectorFinding>>;
}

/// Thrown when a detector breaks a guarantee on a fixture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConformanceError {
    pub detector_id: String,
    pub fixture_name: String,
    pub guarantee: String,
    pub message: String,
}

impl ConformanceError {
    pub fn new(detector_id: &str, fixture_name: &str, guarantee: &str, detail: &str) -> Self {
        Self {
            detector_id: detector_id.to_owned(),
            fixture_name: fixture_name.to_owned(),
            guarantee: guarantee.to_owned(),
            message: format!(
                "Detector \"{detector_id}\" violated the \"{guarantee}\" guarantee for fixture \"{fixture_name}\": {detail}"
            ),
        }
    }

    pub fn to_js_error(&self) -> JsError {
        JsError::new("ConformanceError", self.message.clone())
    }
}

impl std::fmt::Display for ConformanceError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for ConformanceError {}

impl From<ConformanceError> for JsError {
    fn from(error: ConformanceError) -> Self {
        error.to_js_error()
    }
}

pub fn conformance_error_new(
    detector_id: &str,
    fixture_name: &str,
    guarantee: &str,
    detail: &str,
) -> CoreResult<JsError> {
    Ok(ConformanceError::new(detector_id, fixture_name, guarantee, detail).to_js_error())
}

/// One named guarantee a detector must satisfy on every fixture.
pub type ConformanceCheckRun =
    Box<dyn Fn(&dyn ConformanceDetector, &ConformanceFixture) -> CoreResult<()>>;

pub struct ConformanceCheck {
    pub guarantee: String,
    pub run: ConformanceCheckRun,
}

impl ConformanceCheck {
    pub fn new<F>(guarantee: impl Into<String>, run: F) -> Self
    where
        F: Fn(&dyn ConformanceDetector, &ConformanceFixture) -> CoreResult<()> + 'static,
    {
        Self {
            guarantee: guarantee.into(),
            run: Box::new(run),
        }
    }

    pub fn execute(
        &self,
        detector: &dyn ConformanceDetector,
        fixture: &ConformanceFixture,
    ) -> CoreResult<()> {
        (self.run)(detector, fixture)
    }
}

fn normalize_json(value: Value) -> Value {
    match value {
        Value::Number(number) => {
            if number.is_f64()
                && let Some(float) = number.as_f64()
                && float.is_finite()
                && float.fract() == 0.0
                && float.abs() <= 9_007_199_254_740_992.0
            {
                return if float < 0.0 {
                    Value::from(float as i64)
                } else {
                    Value::from(float as u64)
                };
            }
            Value::Number(number)
        }
        Value::Array(items) => Value::Array(items.into_iter().map(normalize_json).collect()),
        Value::Object(object) => Value::Object(
            object
                .into_iter()
                .map(|(key, item)| (key, normalize_json(item)))
                .collect(),
        ),
        other => other,
    }
}

fn js_json_string<T: Serialize>(value: &T) -> CoreResult<String> {
    let value = serde_json::to_value(value).map_err(|error| JsError::error(error.to_string()))?;
    serde_json::to_string(&normalize_json(value)).map_err(|error| JsError::error(error.to_string()))
}

fn expected_findings(
    detector: &dyn ConformanceDetector,
    fixture: &ConformanceFixture,
) -> CoreResult<()> {
    let findings = detector.scan(&fixture.root)?;
    let actual = js_json_string(&findings)?;
    let expected = js_json_string(&fixture.expected_findings)?;
    if actual != expected {
        return Err(JsError::error(format!(
            "expected {expected}, received {actual}"
        )));
    }
    Ok(())
}

/// The expected-findings check; exported so callers can inspect its model or run it alone.
pub fn expected_findings_check() -> ConformanceCheck {
    ConformanceCheck::new("expected findings", expected_findings)
}

/// Runs the expected-findings check for one fixture, without wrapping its error.
pub fn run(detector: &dyn ConformanceDetector, fixture: &ConformanceFixture) -> CoreResult<()> {
    expected_findings(detector, fixture)
}

/// Runs the expected-findings check and any extra checks for every fixture.
pub fn run_detector_conformance<D: ConformanceDetector>(
    detector: &D,
    fixtures: &[ConformanceFixture],
    checks: &[ConformanceCheck],
) -> CoreResult<()> {
    if fixtures.is_empty() {
        return Err(ConformanceError::new(
            detector.id(),
            "(none)",
            "fixture coverage",
            "no fixtures provided",
        )
        .to_js_error());
    }
    let expected = expected_findings_check();
    let detector_ref: &dyn ConformanceDetector = detector;
    for fixture in fixtures {
        for check in std::iter::once(&expected).chain(checks.iter()) {
            match check.execute(detector_ref, fixture) {
                Ok(()) => {}
                Err(error) if error.name == "ConformanceError" => return Err(error),
                Err(error) => {
                    return Err(ConformanceError::new(
                        detector.id(),
                        &fixture.name,
                        &check.guarantee,
                        &error.message,
                    )
                    .to_js_error());
                }
            }
        }
    }
    Ok(())
}

/// Adapter over a JSON-shaped detector value; useful when building cases from recorded inputs.
pub fn value_outcome<T: Serialize>(value: &T) -> CoreResult<Value> {
    serde_json::to_value(value).map_err(|error| JsError::error(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Sample;

    impl ConformanceDetector for Sample {
        fn id(&self) -> &str {
            "sample"
        }

        fn scan(&self, _root: &str) -> CoreResult<Vec<DetectorFinding>> {
            Err(JsError::error("boom"))
        }
    }

    #[test]
    fn wraps_scan_errors_in_conformance_errors() {
        let fixtures = [ConformanceFixture {
            name: "clean".to_owned(),
            root: "/tmp".to_owned(),
            expected_findings: Vec::new(),
        }];
        let error = run_detector_conformance(&Sample, &fixtures, &[]).unwrap_err();
        assert_eq!(error.name, "ConformanceError");
        assert_eq!(
            error.message,
            "Detector \"sample\" violated the \"expected findings\" guarantee for fixture \"clean\": boom"
        );
        let error = run_detector_conformance(&Sample, &[], &[]).unwrap_err();
        assert_eq!(
            error.message,
            "Detector \"sample\" violated the \"fixture coverage\" guarantee for fixture \"(none)\": no fixtures provided"
        );
    }
}
