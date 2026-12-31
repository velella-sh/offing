//! Port of `src/github-api-values.ts`.

use crate::port::required::CoreResult;
use serde_json::Value;

pub fn is_record(value: &Value) -> CoreResult<bool> {
    Ok(value.is_object())
}

pub fn record(value: &Value) -> CoreResult<Option<Value>> {
    Ok(value.is_object().then(|| value.clone()))
}

pub fn positive_integer(value: &Value) -> CoreResult<bool> {
    Ok(value
        .as_f64()
        .filter(|number| {
            number.is_finite()
                && number.fract() == 0.0
                && *number > 0.0
                && *number <= 9_007_199_254_740_991.0
        })
        .is_some())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn record_and_integer_checks_follow_javascript() {
        assert!(is_record(&json!({})).unwrap());
        assert!(!is_record(&json!([])).unwrap());
        assert!(record(&json!(null)).unwrap().is_none());
        assert!(positive_integer(&json!(1)).unwrap());
        assert!(!positive_integer(&json!(0)).unwrap());
        assert!(!positive_integer(&json!(1.5)).unwrap());
        assert!(!positive_integer(&json!("1")).unwrap());
    }
}
