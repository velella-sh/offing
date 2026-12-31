//! Port of `src/ebb-data.ts`, with the baseline replay data loader wired into the active-data path.

use crate::port::required::{CoreResult, JsError};
use crate::port::runtime_identity::detector_identity;
use crate::replay_data::ReplayData;
use serde_json::{Map, Value, json};
use std::sync::{Arc, LazyLock, Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use velella_ebb::cache_paths::default_cache_directory as ebb_default_cache_directory;
use velella_ebb::data::load::{BUNDLED_ECOSYSTEMS, set_data_loader};
use velella_ebb::data::loader::DataLoader;
use velella_ebb::data_signature::SignerPolicy;
use velella_ebb::data_source::{
    ActiveData, DataPinError, DataSourceOptions,
    configure_active_data as ebb_configure_active_data, get_active_data_sync,
};
use velella_ebb::data_status::{STALE_AFTER_DAYS, data_status_from};
use velella_ebb::errors::EbbError;
use velella_ebb::lookup::{
    LOOKUP_SCHEMA_VERSION, LookupFinding, LookupProduct, LookupQuery, LookupResult,
    lookup_product as ebb_lookup_product,
};
use velella_ebb::product_name::{
    ProductRecord, normalize_product_key, product_name_query, products_from_rules,
    rank_products_for_name,
};
use velella_ebb::purl::{identity_of, normalize_purl, parse_purl, purl_identity};
use velella_ebb::purl_alias::{generic_rule_alias, registered_rule_alias};
use velella_ebb::registry::{
    LIFECYCLE_EVENT_PRECEDENCE, deadline_for_version, is_component_rule, is_source_usage_rule,
    validate_registry_v2,
};
use velella_ebb::types::registry::{LifecycleEvent, RegistryRule};
use velella_ebb::vers::compile::{compile_rules_vers, get_compiled_vers};
use velella_ebb::vers::vers_contains;

pub use velella_ebb::data_source::DataPinError as EbbDataPinError;
#[allow(dead_code)]
pub type ExportedDataPinError = DataPinError;

/// The configured options are kept for cache-directory reporting, as the TypeScript module does.
static DATA_OPTIONS: LazyLock<Mutex<Value>> =
    LazyLock::new(|| Mutex::new(Value::Object(Map::new())));

fn replay_loader() -> CoreResult<Option<Arc<ReplayData>>> {
    static REPLAY: OnceLock<Result<Option<Arc<ReplayData>>, String>> = OnceLock::new();
    let cached = REPLAY.get_or_init(|| match crate::replay_data::embedded() {
        Ok(Some(data)) => Ok(Some(Arc::new(data))),
        Ok(None) => Ok(None),
        Err(error) => Err(error),
    });
    match cached {
        Ok(Some(data)) => {
            let loader: Arc<dyn DataLoader> = data.clone();
            set_data_loader(loader);
            Ok(Some(data.clone()))
        }
        Ok(None) => Ok(None),
        Err(error) => Err(JsError::error(error.clone())),
    }
}

fn crate_active_data() -> CoreResult<ActiveData> {
    get_active_data_sync().map_err(|error| {
        let mut mapped = JsError::new("DataPinError", error.error.message.clone())
            .with_code(error.error.code.as_str());
        if error.malformed {
            mapped.code = Some("invalid-data-version".to_owned());
        } else if error.missing {
            mapped.code = Some("data-unavailable".to_owned());
        }
        mapped
    })
}

fn read_with_loader(loader: &dyn DataLoader, path: &str) -> CoreResult<Value> {
    loader
        .read(path)
        .map(|value| (*value).clone())
        .map_err(|error| JsError::error(error.message).with_code(error.code.as_str()))
}

/// A handle over the active data source, either the embedded replay snapshot or Ebb's crate data.
pub struct CoreActiveData {
    pub info: Value,
    loader: Arc<dyn DataLoader>,
}

impl CoreActiveData {
    pub fn read(&self, path: &str) -> CoreResult<Value> {
        read_with_loader(self.loader.as_ref(), path)
    }

    pub fn info(&self) -> &Value {
        &self.info
    }
}

fn options_from_json(options: Option<&Value>) -> (Value, DataSourceOptions) {
    let json_options = options
        .cloned()
        .unwrap_or_else(|| Value::Object(Map::new()));
    let mut parsed = DataSourceOptions::default();
    if let Some(object) = json_options.as_object() {
        parsed.cache_directory = object
            .get("cacheDirectory")
            .and_then(Value::as_str)
            .map(str::to_owned);
        parsed.ebb_version = object
            .get("ebbVersion")
            .and_then(Value::as_str)
            .map(str::to_owned);
        parsed.pinned_version = object
            .get("pinnedVersion")
            .and_then(Value::as_str)
            .map(str::to_owned);
        parsed.signer_policy = object
            .get("signerPolicy")
            .and_then(|value| serde_json::from_value::<SignerPolicy>(value.clone()).ok());
        parsed.trusted_root = object.get("trustedRoot").cloned().map(Arc::new);
    }
    (json_options, parsed)
}

pub fn configure_active_data(options: Option<&Value>) -> CoreResult<()> {
    let (json_options, parsed) = options_from_json(options);
    *DATA_OPTIONS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = json_options;
    ebb_configure_active_data(parsed);
    Ok(())
}

fn replay_info_json(data: &ReplayData) -> Value {
    json!({
        "source": data.info.source,
        "version": data.info.version,
        "createdAt": Value::Null,
        "contentDigest": Value::Null,
        "reviewedThrough": data.info.reviewed_through,
        "signer": Value::Null,
        "warnings": [],
    })
}

fn active_info_json(data: &ActiveData) -> CoreResult<Value> {
    serde_json::to_value(&data.info).map_err(|error| JsError::error(error.to_string()))
}

pub fn get_active_data() -> CoreResult<CoreActiveData> {
    if let Some(replay) = replay_loader()? {
        let loader: Arc<dyn DataLoader> = replay.clone();
        return Ok(CoreActiveData {
            info: replay_info_json(&replay),
            loader,
        });
    }
    let active = crate_active_data()?;
    let info = active_info_json(&active)?;
    let loader: Arc<dyn DataLoader> = Arc::new(active);
    Ok(CoreActiveData { info, loader })
}

fn read_active_file_raw(path: &str) -> CoreResult<Value> {
    if let Some(replay) = replay_loader()? {
        let loader: &dyn DataLoader = replay.as_ref();
        read_with_loader(loader, path)
    } else {
        let active = crate_active_data()?;
        let loader: &dyn DataLoader = &active;
        read_with_loader(loader, path)
    }
}

/// Reads one data file from the active source. Registry v2 documents are validated and their runtime
/// identities mapped exactly as the baseline does.
pub fn load_data_file(path: &str) -> CoreResult<Value> {
    let value = read_active_file_raw(path)?;
    let is_registry_v2 = value
        .as_object()
        .and_then(|object| object.get("schemaVersion"))
        .and_then(Value::as_str)
        == Some("ebb.registry.v2");
    if !is_registry_v2 {
        return Ok(value);
    }
    validate_registry_v2(&value).map_err(|error| JsError::error(error.message))?;
    let mut result = value;
    let mut changed = false;
    if let Some(rules) = result.get_mut("rules").and_then(Value::as_array_mut) {
        for rule in rules {
            let Some(purl) = rule.get("purl").and_then(Value::as_str).map(str::to_owned) else {
                continue;
            };
            let identity = detector_identity(&purl)?;
            if identity != purl {
                if let Some(object) = rule.as_object_mut() {
                    object.insert("purl".to_owned(), Value::String(identity));
                }
                changed = true;
            }
        }
    }
    let _ = changed;
    Ok(result)
}

fn status_now(now: Option<&Value>) -> CoreResult<Option<SystemTime>> {
    let Some(now) = now else {
        return Ok(None);
    };
    match now {
        Value::Null => Ok(None),
        Value::Number(number) => {
            let millis = number.as_f64().unwrap_or(0.0);
            let base = if millis >= 0.0 {
                UNIX_EPOCH + Duration::from_millis(millis as u64)
            } else {
                UNIX_EPOCH - Duration::from_millis((-millis) as u64)
            };
            Ok(Some(base))
        }
        Value::String(text) => {
            let parsed = chrono::DateTime::parse_from_rfc3339(text)
                .map(|date| date.timestamp_millis())
                .or_else(|_| {
                    chrono::NaiveDate::parse_from_str(text, "%Y-%m-%d").map(|date| {
                        date.and_hms_opt(0, 0, 0)
                            .expect("midnight")
                            .and_utc()
                            .timestamp_millis()
                    })
                })
                .map_err(|_| JsError::error(format!("Invalid Date: {text}")))?;
            let time = if parsed >= 0 {
                UNIX_EPOCH + Duration::from_millis(parsed as u64)
            } else {
                UNIX_EPOCH - Duration::from_millis((-parsed) as u64)
            };
            Ok(Some(time))
        }
        _ => Ok(None),
    }
}

fn data_options_cache_directory() -> Option<String> {
    DATA_OPTIONS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get("cacheDirectory")
        .and_then(Value::as_str)
        .map(str::to_owned)
}

fn unix_millis(time: SystemTime) -> i64 {
    match time.duration_since(UNIX_EPOCH) {
        Ok(after) => after.as_millis() as i64,
        Err(before) => -(before.duration().as_millis() as i64),
    }
}

fn parse_js_int(value: &str) -> Option<i64> {
    let trimmed = value
        .trim_start_matches(|character: char| character.is_whitespace() || character == '\u{feff}');
    let mut chars = trimmed.chars().peekable();
    let mut sign = 1i64;
    match chars.peek() {
        Some('+') => {
            chars.next();
        }
        Some('-') => {
            sign = -1;
            chars.next();
        }
        _ => {}
    }
    let mut digits = String::new();
    while let Some(character) = chars.peek() {
        if character.is_ascii_digit() {
            digits.push(*character);
            chars.next();
        } else {
            break;
        }
    }
    if digits.is_empty() {
        return None;
    }
    digits.parse::<i64>().ok().map(|number| sign * number)
}

fn configured_threshold() -> i64 {
    std::env::var("EBB_DATA_MAX_AGE_DAYS")
        .ok()
        .filter(|value| !value.is_empty())
        .and_then(|value| parse_js_int(&value))
        .filter(|days| *days >= 0)
        .unwrap_or(STALE_AFTER_DAYS)
}

fn version_directory_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    bytes.len() >= 10
        && bytes[0..4].iter().all(u8::is_ascii_digit)
        && bytes[4] == b'.'
        && bytes[5..7].iter().all(u8::is_ascii_digit)
        && bytes[7] == b'.'
        && bytes[8..10].iter().all(u8::is_ascii_digit)
}

fn replay_rollback(cache: &str, source: &str, version: &str) -> (bool, Value) {
    let data_dir = std::path::Path::new(cache).join("data");
    let previous = data_dir.join("previous.json");
    if previous.exists() {
        let Ok(raw) = std::fs::read_to_string(&previous) else {
            return (false, Value::Null);
        };
        let Ok(Value::Object(parsed)) = serde_json::from_str::<Value>(&raw) else {
            return (false, Value::Null);
        };
        return match parsed.get("version").and_then(Value::as_str) {
            Some(previous_version) if !previous_version.is_empty() => {
                (true, Value::String(previous_version.to_owned()))
            }
            _ => (false, Value::Null),
        };
    }
    let Ok(entries) = std::fs::read_dir(&data_dir) else {
        return (false, Value::Null);
    };
    let mut versions: Vec<String> = entries
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter_map(|entry| entry.file_name().to_str().map(str::to_owned))
        .filter(|name| version_directory_name(name))
        .filter(|name| source != "cache" || name != version)
        .collect();
    if versions.is_empty() {
        return (false, Value::Null);
    }
    versions.sort();
    let latest = versions.pop().unwrap_or_default();
    (true, Value::String(latest))
}

fn replay_status(data: &ReplayData, now: Option<&Value>) -> CoreResult<Value> {
    let cache = data_options_cache_directory().unwrap_or_else(ebb_default_cache_directory);
    let now = status_now(now)?.unwrap_or_else(SystemTime::now);
    let since_text = format!("{}T00:00:00Z", data.info.reviewed_through);
    let since = chrono::DateTime::parse_from_rfc3339(&since_text)
        .map(|date| date.timestamp_millis())
        .unwrap_or(0);
    let age_days = ((unix_millis(now) - since).div_euclid(86_400_000)).max(0);
    let stale_after_days = configured_threshold();
    let stale = age_days > stale_after_days;
    let (has_rollback, rollback_version) =
        replay_rollback(&cache, &data.info.source, &data.info.version);
    let mut warnings = Vec::new();
    if stale {
        warnings.push(format!(
            "Data is {age_days} days old (exceeds {stale_after_days}d freshness threshold). Run 'ebb update' to refresh."
        ));
    }
    Ok(json!({
        "schemaVersion": "ebb.data-status.v1",
        "source": data.info.source,
        "version": data.info.version,
        "createdAt": Value::Null,
        "contentDigest": Value::Null,
        "reviewedThrough": data.info.reviewed_through,
        "ageDays": age_days,
        "ageBasis": "reviewedThrough",
        "staleAfterDays": stale_after_days,
        "stale": stale,
        "signer": Value::Null,
        "cacheDirectory": cache,
        "origin": "package",
        "cachePath": cache,
        "hasRollback": has_rollback,
        "rollbackVersion": rollback_version,
        "warnings": warnings,
    }))
}

pub fn get_data_status(now: Option<&Value>) -> CoreResult<Value> {
    if let Some(replay) = replay_loader()? {
        return replay_status(&replay, now);
    }
    let data = crate_active_data()?;
    let time = status_now(now)?;
    let cache = data_options_cache_directory();
    let status = data_status_from(&data, time, cache.as_deref(), None);
    serde_json::to_value(status).map_err(|error| JsError::error(error.to_string()))
}

/// Rules from the registries bundled with the active data.
pub fn bundled_rules() -> CoreResult<Vec<Value>> {
    let mut rules = Vec::new();
    for name in ["github-actions", "nodejs", "npm", "python"] {
        let registry = read_active_file_raw(&format!("registry/{name}.json"))?;
        validate_registry_v2(&registry).map_err(|error| JsError::error(error.message))?;
        if let Some(items) = registry.get("rules").and_then(Value::as_array) {
            rules.extend(items.iter().cloned());
        }
    }
    Ok(rules)
}

const MAX_PRODUCT_NAME_LENGTH: usize = 200;

fn replay_typed_identity(value: &str) -> Result<String, EbbError> {
    let mut parsed = parse_purl(&normalize_purl(value)?)?;
    if parsed.kind == "githubactions" {
        parsed.kind = "github".to_owned();
    }
    identity_of(&parsed)
}

fn replay_edit_distance(left: &str, right: &str) -> usize {
    let right: Vec<u16> = right.encode_utf16().collect();
    let mut previous: Vec<usize> = (0..=right.len()).collect();
    for (row, a) in left.encode_utf16().enumerate() {
        let mut current = vec![row + 1];
        for (column, b) in right.iter().enumerate() {
            current.push(
                (previous[column + 1] + 1)
                    .min(current[column] + 1)
                    .min(previous[column] + usize::from(a != *b)),
            );
        }
        previous = current;
    }
    previous[right.len()]
}

fn replay_locale_compare(left: &str, right: &str) -> std::cmp::Ordering {
    const COLLATION: &str = " _-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$0123456789aAbBcCdDeEfFgGhHiIjJkKlLmMnNoOpPqQrRsStTuUvVwWxXyYzZ";
    let primary = |c: char| match COLLATION.find(c.to_ascii_lowercase()) {
        Some(index) => index as u32,
        None => 0x100 + c as u32,
    };
    left.chars()
        .map(primary)
        .cmp(right.chars().map(primary))
        .then_with(|| {
            let upper = |c: char| c.is_ascii_uppercase();
            left.chars().map(upper).cmp(right.chars().map(upper))
        })
}

fn replay_lookup_error(message: impl Into<String>) -> JsError {
    JsError::new("LookupError", message)
}

fn replay_release_history(replay: &ReplayData, purl: Option<&str>) -> Map<String, Value> {
    let mut result = Map::new();
    let Some(purl) = purl else { return result };
    let loader: &dyn DataLoader = replay;
    let Ok(table) = loader.read("registry/tables/release-history.json") else {
        return result;
    };
    let row = table["products"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|row| {
            row["purls"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .any(|value| value == purl || registered_rule_alias(value) == Some(purl))
        });
    let Some(row) = row else { return result };
    if let Some(history) = row.get("history") {
        result.insert("history".to_owned(), history.clone());
    }
    if let (Some(command), Some(source)) =
        (row.get("versionCommand"), row.get("versionCommandSource"))
    {
        result.insert("versionCommand".to_owned(), command.clone());
        result.insert("versionCommandSource".to_owned(), source.clone());
    }
    result
}

fn replay_products(replay: &ReplayData) -> CoreResult<Vec<ProductRecord>> {
    let loader: &dyn DataLoader = replay;
    let mut rules: Vec<RegistryRule> = Vec::new();
    for ecosystem in BUNDLED_ECOSYSTEMS {
        let path = format!("registry/{ecosystem}.json");
        let document = loader
            .read(&path)
            .map_err(|error| JsError::error(error.message))?;
        let registry =
            validate_registry_v2(&document).map_err(|error| JsError::error(error.message))?;
        compile_rules_vers(&registry.rules).map_err(|error| JsError::error(error.message))?;
        rules.extend(registry.rules);
    }
    rules.retain(|rule| !is_source_usage_rule(rule));
    products_from_rules(&rules).map_err(|error| JsError::error(error.message))
}

fn replay_resolve_product<'a>(
    name: &str,
    products: &'a [ProductRecord],
) -> Result<&'a ProductRecord, JsError> {
    if name.to_lowercase().starts_with("pkg:") {
        let identity = replay_typed_identity(name)
            .map_err(|_| replay_lookup_error(format!("Invalid package URL \"{name}\".")))?;
        let mut by_identity = indexmap::IndexMap::new();
        for product in products {
            let purl =
                purl_identity(&product.purl).map_err(|error| JsError::error(error.message))?;
            by_identity.insert(purl, product);
        }
        return by_identity
            .get(&identity)
            .or_else(|| generic_rule_alias(&identity).and_then(|alias| by_identity.get(alias)))
            .copied()
            .ok_or_else(|| {
                replay_lookup_error(format!(
                    "Unknown product \"{name}\". Ebb has no lifecycle rules for this package URL."
                ))
            });
    }
    if let Some(first) = rank_products_for_name(name, products).into_iter().next() {
        return Ok(first);
    }
    let mut query = product_name_query(name);
    if query.is_empty() {
        query = normalize_product_key(name);
    }
    let mut ranked: Vec<(usize, &ProductRecord)> = products
        .iter()
        .map(|product| {
            let distance = product
                .aliases
                .iter()
                .map(|alias| replay_edit_distance(&query, alias))
                .min()
                .unwrap_or(usize::MAX);
            (distance, product)
        })
        .collect();
    ranked.sort_by(|(a, left), (b, right)| {
        a.cmp(b)
            .then_with(|| replay_locale_compare(&left.id, &right.id))
    });
    let mut suggestions: Vec<String> = Vec::new();
    for (_, product) in ranked.into_iter().take(3) {
        let quoted = format!("\"{}\"", product.name);
        if !suggestions.contains(&quoted) {
            suggestions.push(quoted);
        }
    }
    Err(replay_lookup_error(format!(
        "Unknown product \"{name}\". Did you mean {}?",
        suggestions.join(", ")
    )))
}

fn replay_lookup_matches_version(rule: &RegistryRule, version: &str) -> CoreResult<bool> {
    let range = get_compiled_vers(rule).map_err(|error| JsError::error(error.message))?;
    let mut candidates = vec![version.to_owned()];
    if !version.is_empty() && version.bytes().all(|byte| byte.is_ascii_digit()) {
        candidates.push(format!("{version}.0.0"));
    }
    Ok(candidates
        .iter()
        .any(|candidate| vers_contains(&range, candidate).unwrap_or(false)))
}

fn replay_lookup_finding(rule: &RegistryRule, version: Option<&str>) -> LookupFinding {
    let deadline = match version {
        None => rule.deadline.clone(),
        Some(version) => deadline_for_version(rule, version),
    };
    LookupFinding {
        rule_id: rule.id.clone(),
        ecosystem: rule.ecosystem.clone(),
        event: rule.event,
        severity: rule.severity,
        title: rule.title.clone(),
        summary: rule.summary.clone(),
        deadline,
        release_date: rule.release_date.clone(),
        lts: rule.lts.filter(|lts| *lts),
        replacement: rule.replacement.clone(),
        affected_versions: rule.vers.clone(),
        sources: rule.sources.clone(),
    }
}

fn replay_lookup(
    replay: &ReplayData,
    name: &str,
    version: Option<&str>,
) -> CoreResult<LookupResult> {
    let products = replay_products(replay)?;
    let product = replay_resolve_product(name, &products)?;
    let mut findings = Vec::new();
    for rule in product.rules.iter().filter(|rule| is_component_rule(rule)) {
        if match version {
            None => true,
            Some(version) => replay_lookup_matches_version(rule, version)?,
        } {
            findings.push(replay_lookup_finding(rule, version));
        }
    }
    findings.sort_by(|left, right| {
        let undated = |finding: &LookupFinding| finding.deadline.is_none();
        undated(left)
            .cmp(&undated(right))
            .then_with(|| {
                replay_locale_compare(
                    left.deadline.as_deref().unwrap_or_default(),
                    right.deadline.as_deref().unwrap_or_default(),
                )
            })
            .then_with(|| replay_locale_compare(&left.rule_id, &right.rule_id))
    });
    let primary = LIFECYCLE_EVENT_PRECEDENCE
        .iter()
        .find_map(|event| findings.iter().find(|finding| finding.event == *event));
    let deadline = findings
        .iter()
        .filter(|finding| {
            finding.event != LifecycleEvent::EndOfActiveSupport
                || primary.is_some_and(|first| first.event == finding.event)
        })
        .filter_map(|finding| finding.deadline.clone())
        .min();
    let status = primary.map_or("supported", |finding| finding.event.as_str());
    let replacement = primary.and_then(|finding| finding.replacement.clone());
    let purl = purl_identity(&product.purl).ok();
    Ok(LookupResult {
        schema_version: LOOKUP_SCHEMA_VERSION,
        query: LookupQuery {
            name: name.to_owned(),
            version: version.map(str::to_owned),
        },
        product: LookupProduct {
            id: product.id.clone(),
            purl: product.purl.clone(),
            name: product.name.clone(),
            ecosystems: product.ecosystems.clone(),
        },
        version: version.map(str::to_owned),
        status,
        deadline,
        replacement,
        findings,
        release_history: replay_release_history(replay, purl.as_deref()),
    })
}

pub fn lookup_product(name: &str, version: Option<&str>) -> CoreResult<Value> {
    let units = name.encode_utf16().count();
    if units > MAX_PRODUCT_NAME_LENGTH && !name.to_lowercase().starts_with("pkg:") {
        return Err(JsError::new(
            "LookupError",
            format!(
                "Unknown product: the name is longer than {MAX_PRODUCT_NAME_LENGTH} characters."
            ),
        ));
    }
    let result = if let Some(replay) = replay_loader()? {
        replay_lookup(&replay, name, version)?
    } else {
        ebb_lookup_product(name, version).map_err(|error| {
            let is_lookup = error.message.starts_with("Unknown product")
                || error.message.starts_with("Invalid package URL");
            JsError::new(
                if is_lookup { "LookupError" } else { "Error" },
                error.message,
            )
        })?
    };
    let mut value =
        serde_json::to_value(&result).map_err(|error| JsError::error(error.to_string()))?;
    let purl = result.product.purl.clone();
    let identity = detector_identity(&purl)?;
    if identity != purl
        && let Some(product) = value.get_mut("product").and_then(Value::as_object_mut)
    {
        let product_name = identity
            .strip_prefix("pkg:generic/")
            .unwrap_or(&identity)
            .to_owned();
        product.insert("purl".to_owned(), Value::String(identity));
        product.insert(
            "id".to_owned(),
            Value::String(format!("generic-{product_name}")),
        );
        product.insert("name".to_owned(), Value::String(product_name));
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::port::node_file_system::NodeFileSystem;
    use crate::types::ScanFileSystem;
    use serde_json::json;

    #[test]
    fn long_non_purl_names_are_rejected_before_lookup() {
        let name = "a".repeat(201);
        let error = lookup_product(&name, None).unwrap_err();
        assert_eq!(error.name, "LookupError");
        assert_eq!(
            error.message,
            "Unknown product: the name is longer than 200 characters."
        );
    }

    #[test]
    fn reads_the_bundled_nodejs_registry() {
        let file = load_data_file("registry/nodejs.json").unwrap();
        assert_eq!(file["schemaVersion"], "ebb.registry.v2");
    }

    #[test]
    fn opt_in_replay_build_uses_the_baseline_npm_data() {
        if crate::replay_data::embedded().unwrap().is_none() {
            return;
        }
        let file = load_data_file("registry/npm.json").unwrap();
        assert_eq!(file["rules"].as_array().unwrap().len(), 410);
        assert_eq!(file["rules"][0]["id"], "npm.package.request.deprecated");
        let status = get_data_status(Some(&json!("2026-12-31T12:00:00Z"))).unwrap();
        assert_eq!(status["source"], "bundled");
        assert_eq!(status["version"], "0.3.4");
        assert_eq!(status["reviewedThrough"], "2026-12-30");
        let rules = bundled_rules().unwrap();
        assert!(
            rules
                .iter()
                .any(|rule| rule["id"] == "npm.package.request.deprecated")
        );
        let eol20 = rules
            .iter()
            .find(|rule| rule["id"] == "nodejs.runtime.eol-20")
            .unwrap();
        assert_eq!(eol20["purl"], "pkg:github/nodejs/node");
        let py39 = rules
            .iter()
            .find(|rule| rule["id"] == "python.runtime.eol-3.9-and-older")
            .unwrap();
        assert_eq!(py39["purl"], "pkg:github/python/cpython");
        let lookup = lookup_product("request", Some("2.88.2")).unwrap();
        assert_eq!(lookup["product"]["purl"], "pkg:npm/request");
        assert_eq!(lookup["status"], "deprecated");
        assert_eq!(
            lookup["findings"][0]["ruleId"],
            "npm.package.request.deprecated"
        );
    }

    #[test]
    fn parses_javascript_integer_prefixes_for_the_freshness_threshold() {
        assert_eq!(parse_js_int("45days"), Some(45));
        assert_eq!(parse_js_int(" -12x"), Some(-12));
        assert_eq!(parse_js_int("+7"), Some(7));
        assert_eq!(parse_js_int("days"), None);
        assert_eq!(parse_js_int(""), None);
    }

    #[test]
    fn reports_rollback_data_from_the_cache() {
        let root = NodeFileSystem
            .make_temporary_directory("offing-ebb-rollback-")
            .unwrap();
        let data = std::path::Path::new(&root).join("data");
        std::fs::create_dir_all(&data).unwrap();
        std::fs::write(data.join("previous.json"), "{\"version\":\"0.3.3\"}").unwrap();
        assert_eq!(
            replay_rollback(&root, "bundled", "0.3.4"),
            (true, json!("0.3.3"))
        );
        std::fs::write(data.join("previous.json"), "not json").unwrap();
        assert_eq!(
            replay_rollback(&root, "bundled", "0.3.4"),
            (false, Value::Null)
        );
        std::fs::remove_dir_all(&root).unwrap();
        let root = NodeFileSystem
            .make_temporary_directory("offing-ebb-rollback-dirs-")
            .unwrap();
        let data = std::path::Path::new(&root).join("data");
        std::fs::create_dir_all(data.join("2026.01.01")).unwrap();
        std::fs::create_dir_all(data.join("2026.02.01")).unwrap();
        std::fs::create_dir_all(data.join("notes")).unwrap();
        assert_eq!(
            replay_rollback(&root, "bundled", "2026.02.01"),
            (true, json!("2026.02.01"))
        );
        assert_eq!(
            replay_rollback(&root, "cache", "2026.02.01"),
            (true, json!("2026.01.01"))
        );
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn normal_build_uses_the_configured_crate_data_path() {
        if crate::replay_data::embedded().unwrap().is_some() {
            return;
        }
        configure_active_data(Some(&json!({"pinnedVersion": "bundled"}))).unwrap();
        let file = load_data_file("registry/nodejs.json").unwrap();
        assert_eq!(file["schemaVersion"], "ebb.registry.v2");
        let status = get_data_status(None).unwrap();
        assert_eq!(status["source"], "bundled");
    }
}
