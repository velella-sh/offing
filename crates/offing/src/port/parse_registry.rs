//! Port of `src/parse-registry.ts`.

use crate::port::required::{CoreResult, JsError};
use velella_ebb::packed::compact_registry::decode_registry;

/// Ebb packs npm registries, while editable registries and fixtures use plain JSON.
pub fn parse_registry(text: &str) -> CoreResult<serde_json::Value> {
    let value: serde_json::Value =
        serde_json::from_str(text).map_err(|error| JsError::syntax_error(error.to_string()))?;
    decode_registry(&value).map_err(|error| JsError::error(error.message))
}
