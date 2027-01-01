//! Package-local adapters for the Wave 2 Specialized Detectors package.
//!
//! The deferred Source Usage imports (`src/source-usage.ts` and the Dart/Swift dynamic
//! reference scanners in `src/usage/dynamic-references.ts`) stay injectable until Source Usage
//! lands; production wiring is left to the integration step.

use crate::port::required::{CoreResult, JsError};
use crate::types::{
    DetectorUnclassifiedReference, SourceLocation, SourceUsageAnalysis, SourceUsageContract,
};
use serde_json::Value;

pub trait SpecialUsageBoundary {
    fn analyze(
        &self,
        root: &str,
        contracts: &[SourceUsageContract],
        options: Option<&Value>,
    ) -> CoreResult<Vec<SourceUsageAnalysis>>;

    fn find_dart_dynamic_references(&self, root: &str) -> CoreResult<Vec<Value>>;

    fn find_swift_dynamic_references(&self, root: &str) -> CoreResult<Vec<Value>>;
}

/// Production entry point until the Source Usage package is wired in.
pub struct DeferredSpecialUsage;

impl SpecialUsageBoundary for DeferredSpecialUsage {
    fn analyze(
        &self,
        root: &str,
        contracts: &[SourceUsageContract],
        options: Option<&Value>,
    ) -> CoreResult<Vec<SourceUsageAnalysis>> {
        crate::port::source_usage::analyze_source_usage(root, contracts, options)
            .map_err(|error| JsError::error(error.to_string()))
    }

    fn find_dart_dynamic_references(&self, root: &str) -> CoreResult<Vec<Value>> {
        crate::port::usage::dynamic_references::find_dart_dynamic_references(root, None)
            .map_err(|error| JsError::error(error.to_string()))
    }

    fn find_swift_dynamic_references(&self, root: &str) -> CoreResult<Vec<Value>> {
        crate::port::usage::dynamic_references::find_swift_dynamic_references(root, None)
            .map_err(|error| JsError::error(error.to_string()))
    }
}

pub fn unclassified_reference(component: &str, reference: &Value) -> DetectorUnclassifiedReference {
    let path = reference.get("path").and_then(Value::as_str).unwrap_or("");
    let line = reference.get("line").and_then(Value::as_f64);
    let column = reference.get("column").and_then(Value::as_f64);
    DetectorUnclassifiedReference {
        component: component.to_owned(),
        reference: reference
            .get("reference")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        reason: reference
            .get("reason")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        location: SourceLocation {
            path: path.to_owned(),
            line,
            column,
            json_pointer: None,
        },
    }
}
