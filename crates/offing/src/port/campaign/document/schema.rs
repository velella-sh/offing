//! Minimal JSON Schema validation for the packaged Offing schemas and recordings.
//!
//! The schemas use a small, fixed subset of draft 2020-12. The error keyword and instance path mirror
//! the first Ajv error so callers can report the same validation keyword without leaking values.

use std::collections::HashMap;

use serde_json::Value;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidationError {
    pub instance_path: String,
    pub message: String,
    pub keyword: String,
}

pub struct SchemaSet {
    roots: HashMap<String, Value>,
}

impl SchemaSet {
    pub fn new(schemas: &[(&str, &str)]) -> Self {
        let mut roots = HashMap::new();
        for (name, text) in schemas {
            if let Ok(value) = serde_json::from_str::<Value>(text) {
                if let Some(id) = value.get("$id").and_then(Value::as_str) {
                    roots.insert(id.to_owned(), value.clone());
                    if let Some(basename) = id.rsplit('/').next() {
                        roots.insert(basename.to_owned(), value.clone());
                    }
                }
                roots.insert((*name).to_owned(), value);
            }
        }
        Self { roots }
    }

    pub fn root(&self, name: &str) -> Option<&Value> {
        self.roots.get(name)
    }

    fn resolve<'a>(&'a self, schema: &'a Value, reference: &str) -> Option<&'a Value> {
        let (base, fragment) = match reference.split_once('#') {
            Some((base, fragment)) => (base, Some(fragment)),
            None => (reference, None),
        };
        let root = if base.is_empty() {
            schema
        } else {
            self.roots.get(base).or_else(|| {
                let basename = base.rsplit('/').next().unwrap_or(base);
                self.roots.get(basename)
            })?
        };
        match fragment {
            None | Some("") => Some(root),
            Some(fragment) => {
                let pointer = format!(
                    "/{}",
                    fragment
                        .trim_start_matches('/')
                        .replace("~1", "/")
                        .replace("~0", "~")
                );
                root.pointer(&pointer)
            }
        }
    }
}

fn js_equal(left: &Value, right: &Value) -> bool {
    left == right
}

fn type_matches(expected: &str, value: &Value) -> bool {
    match expected {
        "null" => value.is_null(),
        "boolean" => value.is_boolean(),
        "object" => value.is_object(),
        "array" => value.is_array(),
        "string" => value.is_string(),
        "number" => value.is_number(),
        "integer" => value
            .as_f64()
            .is_some_and(|number| number.is_finite() && number.fract() == 0.0),
        _ => true,
    }
}

fn path_push(path: &str, key: &str) -> String {
    format!("{path}/{}", key.replace('~', "~0").replace('/', "~1"))
}

fn pattern_matches(pattern: &str, value: &str) -> bool {
    fancy_regex::Regex::new(pattern)
        .ok()
        .and_then(|regex| regex.is_match(value).ok())
        .unwrap_or(false)
}

fn check_format(format: &str, value: &str) -> bool {
    match format {
        "date" => velella_ebb::registry::is_iso_date(&Value::String(value.to_owned())),
        "date-time" => {
            let parsed = chrono::DateTime::parse_from_rfc3339(value);
            match parsed {
                Ok(instant) => {
                    value.len() == 24
                        && instant
                            .with_timezone(&chrono::Utc)
                            .to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
                            == value
                }
                Err(_) => false,
            }
        }
        _ => true,
    }
}

fn error(path: &str, keyword: &str, message: String) -> Option<ValidationError> {
    Some(ValidationError {
        instance_path: path.to_owned(),
        message,
        keyword: keyword.to_owned(),
    })
}

fn validate_node(
    schemas: &SchemaSet,
    root_schema: &Value,
    schema: &Value,
    value: &Value,
    path: &str,
    formats: bool,
) -> Option<ValidationError> {
    let object = schema.as_object()?;
    if let Some(reference) = object.get("$ref").and_then(Value::as_str) {
        if let Some(target) = schemas.resolve(root_schema, reference)
            && let Some(error) = validate_node(schemas, root_schema, target, value, path, formats)
        {
            return Some(error);
        }
        return None;
    }
    if let Some(types) = object.get("type") {
        let expected: Vec<&str> = match types {
            Value::String(text) => vec![text.as_str()],
            Value::Array(items) => items.iter().filter_map(Value::as_str).collect(),
            _ => Vec::new(),
        };
        if !expected.is_empty() && !expected.iter().any(|kind| type_matches(kind, value)) {
            return error(path, "type", format!("must be {}", expected.join(",")));
        }
    }
    if let Some(constant) = object.get("const")
        && !js_equal(value, constant)
    {
        return error(path, "const", "must be equal to constant".into());
    }
    if let Some(enumeration) = object.get("enum").and_then(Value::as_array)
        && !enumeration
            .iter()
            .any(|candidate| js_equal(value, candidate))
    {
        return error(
            path,
            "enum",
            "must be equal to one of the allowed values".into(),
        );
    }
    if let Some(not_schema) = object.get("not")
        && validate_node(schemas, root_schema, not_schema, value, path, formats).is_none()
    {
        return error(path, "not", "must NOT be valid".into());
    }
    if let Some(all_of) = object.get("allOf").and_then(Value::as_array) {
        for branch in all_of {
            if let Some(error) = validate_node(schemas, root_schema, branch, value, path, formats) {
                return Some(error);
            }
        }
    }
    if let Some(any_of) = object.get("anyOf").and_then(Value::as_array) {
        let mut first_error: Option<ValidationError> = None;
        let mut passing = false;
        for branch in any_of {
            match validate_node(schemas, root_schema, branch, value, path, formats) {
                Some(issue) => {
                    if first_error.is_none() {
                        first_error = Some(issue);
                    }
                }
                None => {
                    passing = true;
                    break;
                }
            }
        }
        if !passing {
            return first_error
                .or_else(|| error(path, "anyOf", "must match a schema in anyOf".into()));
        }
    }
    if let Some(one_of) = object.get("oneOf").and_then(Value::as_array) {
        let mut passing = 0usize;
        let mut first_error: Option<ValidationError> = None;
        for branch in one_of {
            match validate_node(schemas, root_schema, branch, value, path, formats) {
                Some(error) => {
                    if first_error.is_none() {
                        first_error = Some(error);
                    }
                }
                None => passing += 1,
            }
        }
        if passing > 1 {
            return error(
                path,
                "oneOf",
                "must match exactly one schema in oneOf".into(),
            );
        }
        if passing == 0 {
            return first_error.or_else(|| {
                error(
                    path,
                    "oneOf",
                    "must match exactly one schema in oneOf".into(),
                )
            });
        }
    }
    if let Some(condition) = object.get("if") {
        if validate_node(schemas, root_schema, condition, value, path, formats).is_none() {
            if let Some(then_schema) = object.get("then")
                && let Some(error) =
                    validate_node(schemas, root_schema, then_schema, value, path, formats)
            {
                return Some(error);
            }
        } else if let Some(else_schema) = object.get("else")
            && let Some(error) =
                validate_node(schemas, root_schema, else_schema, value, path, formats)
        {
            return Some(error);
        }
    }
    if let Some(text) = value.as_str() {
        if let Some(minimum) = object.get("minLength").and_then(Value::as_u64)
            && text.chars().count() < minimum as usize
        {
            return error(
                path,
                "minLength",
                format!("must NOT have fewer than {minimum} characters"),
            );
        }
        if let Some(maximum) = object.get("maxLength").and_then(Value::as_u64)
            && text.chars().count() > maximum as usize
        {
            return error(
                path,
                "maxLength",
                format!("must NOT have more than {maximum} characters"),
            );
        }
        if let Some(pattern) = object.get("pattern").and_then(Value::as_str)
            && !pattern_matches(pattern, text)
        {
            return error(path, "pattern", format!("must match pattern \"{pattern}\""));
        }
        if formats
            && let Some(format) = object.get("format").and_then(Value::as_str)
            && !check_format(format, text)
        {
            return error(path, "format", format!("must match format \"{format}\""));
        }
    }
    if let Some(number) = value.as_f64() {
        if let Some(minimum) = object.get("minimum").and_then(Value::as_f64)
            && number < minimum
        {
            return error(
                path,
                "minimum",
                format!("must be >= {}", velella_ebb::validate::js::number(minimum)),
            );
        }
        if let Some(maximum) = object.get("maximum").and_then(Value::as_f64)
            && number > maximum
        {
            return error(
                path,
                "maximum",
                format!("must be <= {}", velella_ebb::validate::js::number(maximum)),
            );
        }
    }
    if let Some(items) = value.as_array() {
        if let Some(minimum) = object.get("minItems").and_then(Value::as_u64)
            && items.len() < minimum as usize
        {
            return error(
                path,
                "minItems",
                format!("must NOT have fewer than {minimum} items"),
            );
        }
        if let Some(maximum) = object.get("maxItems").and_then(Value::as_u64)
            && items.len() > maximum as usize
        {
            return error(
                path,
                "maxItems",
                format!("must NOT have more than {maximum} items"),
            );
        }
        if let Some(prefix) = object.get("prefixItems").and_then(Value::as_array) {
            for (index, schema_item) in prefix.iter().enumerate() {
                if let Some(item) = items.get(index)
                    && let Some(error) = validate_node(
                        schemas,
                        root_schema,
                        schema_item,
                        item,
                        &path_push(path, &index.to_string()),
                        formats,
                    )
                {
                    return Some(error);
                }
            }
        }
        if let Some(item_schema) = object.get("items").and_then(Value::as_object) {
            let start = object
                .get("prefixItems")
                .and_then(Value::as_array)
                .map_or(0, Vec::len);
            for (index, item) in items.iter().enumerate().skip(start) {
                if let Some(error) = validate_node(
                    schemas,
                    root_schema,
                    &Value::Object(item_schema.clone()),
                    item,
                    &path_push(path, &index.to_string()),
                    formats,
                ) {
                    return Some(error);
                }
            }
        }
        if object.get("uniqueItems").and_then(Value::as_bool) == Some(true) {
            for left in 0..items.len() {
                for right in left + 1..items.len() {
                    if js_equal(&items[left], &items[right]) {
                        return error(
                            path,
                            "uniqueItems",
                            format!(
                                "must NOT have duplicate items (items ## {right} and {left} are identical)"
                            ),
                        );
                    }
                }
            }
        }
    }
    if let Some(map) = value.as_object() {
        if let Some(required) = object.get("required").and_then(Value::as_array) {
            for key in required.iter().filter_map(Value::as_str) {
                if !map.contains_key(key) {
                    return error(
                        path,
                        "required",
                        format!("must have required property '{key}'"),
                    );
                }
            }
        }
        if let Some(additional) = object.get("additionalProperties") {
            let known: Vec<&str> = object
                .get("properties")
                .and_then(Value::as_object)
                .map(|properties| properties.keys().map(String::as_str).collect())
                .unwrap_or_default();
            for (key, property) in map {
                if known.contains(&key.as_str()) {
                    continue;
                }
                match additional {
                    Value::Bool(false) => {
                        return error(
                            path,
                            "additionalProperties",
                            "must NOT have additional properties".into(),
                        );
                    }
                    Value::Object(_) => {
                        if let Some(error) = validate_node(
                            schemas,
                            root_schema,
                            additional,
                            property,
                            &path_push(path, key),
                            formats,
                        ) {
                            return Some(error);
                        }
                    }
                    _ => {}
                }
            }
        }
        if let Some(properties) = object.get("properties").and_then(Value::as_object) {
            for (key, property_schema) in properties {
                if let Some(property) = map.get(key)
                    && let Some(error) = validate_node(
                        schemas,
                        root_schema,
                        property_schema,
                        property,
                        &path_push(path, key),
                        formats,
                    )
                {
                    return Some(error);
                }
            }
        }
    }
    None
}

pub fn first_error(
    schemas: &SchemaSet,
    schema: &Value,
    value: &Value,
    formats: bool,
) -> Option<ValidationError> {
    validate_node(schemas, schema, schema, value, "", formats)
}
