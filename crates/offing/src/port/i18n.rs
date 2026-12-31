//! Port of `src/i18n.ts`.

use crate::port::i18n::types::Entries;
use crate::port::offing_error::js_number_to_string;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::OnceLock;

pub mod commands;
pub mod doctor;
pub mod help;
pub mod messages;
pub mod setup;
pub mod types;

pub type Catalog = BTreeMap<String, String>;

pub const LANGUAGES: [&str; 6] = ["en", "zh", "ja", "es", "pt", "fa"];
const CATALOG_CODES: [&str; 5] = ["zh", "ja", "es", "pt", "fa"];
const TRANSLATED_COMMANDS: [&str; 10] = [
    "scan", "explain", "init", "setup", "doctor", "watch", "plan", "fleet", "receipt", "fix",
];

struct CatalogSet {
    catalogs: BTreeMap<&'static str, Catalog>,
}

fn merged_entries() -> Entries {
    let mut merged = Entries::new();
    for entries in [
        help::entries(),
        messages::entries(),
        commands::entries(),
        setup::entries(),
        doctor::entries(),
    ] {
        for (message, translations) in entries {
            merged.insert(message.clone(), translations.clone());
        }
    }
    merged
}

fn catalog_set() -> &'static CatalogSet {
    static SET: OnceLock<CatalogSet> = OnceLock::new();
    SET.get_or_init(|| {
        let entries = merged_entries();
        let mut catalogs = BTreeMap::new();
        for (index, code) in CATALOG_CODES.iter().enumerate() {
            let catalog = entries
                .iter()
                .map(|(message, translations)| (message.clone(), translations[index].clone()))
                .collect();
            catalogs.insert(*code, catalog);
        }
        CatalogSet { catalogs }
    })
}

pub fn column(index: f64) -> Catalog {
    if index.fract() != 0.0 || !(0.0..5.0).contains(&index) {
        return Catalog::new();
    }
    catalog_set().catalogs[CATALOG_CODES[index as usize]].clone()
}

pub fn is_catalog(code: &str) -> bool {
    CATALOG_CODES.contains(&code)
}

pub fn catalog_for(code: &str) -> Option<&'static Catalog> {
    catalog_set().catalogs.get(code)
}

thread_local! {
    static ACTIVE: RefCell<Option<&'static Catalog>> = const { RefCell::new(None) };
}

pub fn set_language(code: &str) {
    let active = if is_catalog(code) {
        catalog_for(code)
    } else {
        None
    };
    ACTIVE.with(|slot| *slot.borrow_mut() = active);
}

fn placeholder_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| Regex::new(r"\{([A-Za-z0-9_]+)\}").unwrap())
}

fn value_text(value: &Value) -> String {
    if let Some(label) = crate::port::offing_error::js_non_finite_text(value) {
        return label.to_string();
    }
    match value {
        Value::String(text) => crate::port::offing_error::js_lossy_text(text),
        Value::Number(number) => number
            .as_f64()
            .map(js_number_to_string)
            .unwrap_or_else(|| number.to_string()),
        Value::Bool(value) => value.to_string(),
        Value::Null => "null".into(),
        other => other.to_string(),
    }
}

/// The message in the active language, with `{name}` placeholders filled from `values`.
pub fn t(message: &str, values: Option<&Value>) -> String {
    let translated = ACTIVE.with(|slot| {
        slot.borrow()
            .as_ref()
            .and_then(|catalog| catalog.get(message))
            .cloned()
    });
    let source = translated.unwrap_or_else(|| message.to_string());
    let values: Option<&Map<String, Value>> = values.and_then(Value::as_object);
    placeholder_pattern()
        .replace_all(&source, |captures: &regex::Captures<'_>| {
            let whole = captures.get(0).map(|item| item.as_str()).unwrap_or("");
            let name = captures.get(1).map(|item| item.as_str()).unwrap_or("");
            match values.and_then(|values| values.get(name)) {
                Some(Value::Null) | None => whole.to_string(),
                Some(value) => value_text(value),
            }
        })
        .into_owned()
}

/// The language `LC_ALL`, `LC_MESSAGES` or `LANG` asks for, in POSIX order.
pub fn environment_language(env: &Value) -> String {
    let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|key| {
            env.get(*key)
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
        })
        .unwrap_or("");
    let code = locale
        .split(['_', '.', '@', '-'])
        .next()
        .unwrap_or("")
        .to_lowercase();
    if is_catalog(&code) { code } else { "en".into() }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguageFlag {
    pub args: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flag: Option<String>,
}

fn is_lang_flag(argument: &str) -> bool {
    argument == "--lang" || argument.starts_with("--lang=")
}

/// Removes `--lang <code>` from the first `limit` arguments.
pub fn take_language_flag(args: &[String], limit: f64) -> LanguageFlag {
    let mut rest = args.to_vec();
    let at = rest.iter().enumerate().find_map(|(index, argument)| {
        ((index as f64) < limit && is_lang_flag(argument)).then_some(index)
    });
    let Some(at) = at else {
        return LanguageFlag {
            args: rest,
            flag: None,
        };
    };
    let inline = rest[at].starts_with("--lang=");
    let flag = if inline {
        Some(rest[at]["--lang=".len()..].to_string())
    } else {
        rest.get(at + 1).cloned()
    };
    let remove = if inline || flag.is_none() { 1 } else { 2 };
    rest.drain(at..(at + remove).min(rest.len()));
    LanguageFlag {
        args: rest,
        flag: Some(flag.unwrap_or_default()),
    }
}

/// True when the invocation prints for a person: never for `--json` or another `--format`.
pub fn is_translatable(args: &[String], known: bool) -> bool {
    let format = args.iter().position(|argument| argument == "--format");
    if args.iter().any(|argument| argument == "--json")
        || format.is_some_and(|index| args.get(index + 1).map(String::as_str) != Some("text"))
    {
        return false;
    }
    let name = args.iter().find(|argument| argument.as_str() != "--debug");
    let Some(name) = name else {
        return true;
    };
    if name.starts_with('-')
        || args
            .iter()
            .any(|argument| argument == "--help" || argument == "-h")
    {
        return true;
    }
    !known || TRANSLATED_COMMANDS.contains(&name.as_str())
}
