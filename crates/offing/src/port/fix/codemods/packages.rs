use crate::port::required::JsError;

/// Maps an Ebb parse error to the JavaScript error the baseline throws.
pub(crate) fn ebb_error(error: velella_ebb::errors::EbbError) -> JsError {
    let code = error.code.as_str();
    let name = match code {
        "invalid-version" => "VersError",
        "invalid-purl" => "PurlError",
        _ => "EbbError",
    };
    JsError::new(name, error.message).with_code(code)
}

pub mod coordinates;

pub mod index;

pub mod npm;

pub mod python;

pub mod ranges;

pub mod specifiers;
