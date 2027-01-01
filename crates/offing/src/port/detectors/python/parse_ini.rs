//! Port of `src/detectors/python/parse-ini.ts`.

use crate::port::detectors::python::shared::js_split_lines;
use crate::port::detectors::python::types::Declaration;
use crate::port::required::{CoreResult, js_trim};
use fancy_regex::Regex as FancyRegex;
use indexmap::IndexSet;
use regex::Regex;
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IniFile {
    SetupCfg,
    ToxIni,
}

impl IniFile {
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "setup.cfg" => Some(Self::SetupCfg),
            "tox.ini" => Some(Self::ToxIni),
            _ => None,
        }
    }
}

static ENV_TOKEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:[^,\s{}]+|\{[^{}]*\})+").expect("env token"));
static TOX_PY: LazyLock<FancyRegex> = LazyLock::new(|| {
    FancyRegex::new(r"(?:^|-)py(?:([0-9])([0-9]{1,2})|\{([0-9]{2,3}(?:,\s*[0-9]{2,3})*)\})(?=-|$)")
        .expect("tox py")
});
static COMMENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:^|\s)[#;].*$").expect("comment"));
static HEADER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\[([^\]]+)\]$").expect("header"));
static OPTION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([A-Za-z0-9_-]+)\s*[=:]\s*(.*)$").expect("option"));
static PIN_SPLIT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r",\s*").expect("pin split"));

pub fn is_runtime_option(name: IniFile, section: &str, option: Option<&str>) -> bool {
    match name {
        IniFile::SetupCfg => section == "options" && option == Some("python_requires"),
        IniFile::ToxIni => section == "tox" && matches!(option, Some("envlist" | "env_list")),
    }
}

pub fn tox_python_versions(value: &str) -> IndexSet<String> {
    let mut versions = IndexSet::new();
    for found in ENV_TOKEN.find_iter(value) {
        let environment = found.as_str();
        if let Ok(Some(python)) = TOX_PY.captures(environment) {
            let pins: Vec<String> = if let Some(group3) = python.get(3) {
                PIN_SPLIT
                    .split(group3.as_str())
                    .map(str::to_owned)
                    .collect()
            } else {
                let one = python.get(1).map(|value| value.as_str()).unwrap_or("0");
                let two = python.get(2).map(|value| value.as_str()).unwrap_or("0");
                vec![format!("{one}{two}")]
            };
            for pin in pins {
                let mut chars = pin.chars();
                let Some(first) = chars.next() else {
                    continue;
                };
                let rest: String = chars.collect();
                let number = rest.parse::<i64>().unwrap_or(0);
                versions.insert(format!("{first}.{number}"));
            }
        }
    }
    versions
}

pub fn ini_declarations(
    path: &str,
    name: IniFile,
    line: f64,
    value: &str,
    previous: Option<&mut Declaration>,
) -> Vec<Declaration> {
    match name {
        IniFile::SetupCfg => {
            if let Some(previous) = previous {
                previous.value.push(',');
                previous.value.push_str(value);
                Vec::new()
            } else {
                vec![Declaration {
                    path: path.to_owned(),
                    line,
                    value: value.to_owned(),
                    kind: "compatibility range".to_owned(),
                    identity: None,
                    notebook: None,
                }]
            }
        }
        IniFile::ToxIni => tox_python_versions(value)
            .into_iter()
            .map(|version| Declaration {
                path: path.to_owned(),
                line,
                value: version.clone(),
                kind: "pinned runtime".to_owned(),
                identity: Some(version),
                notebook: None,
            })
            .collect(),
    }
}

pub fn collect_ini_runtime(
    path: &str,
    contents: &str,
    name: IniFile,
) -> CoreResult<Vec<Declaration>> {
    let mut declarations: Vec<Declaration> = Vec::new();
    let mut section = String::new();
    let mut active = false;
    let mut option_indent = 0usize;
    for (index, raw_line) in js_split_lines(contents).into_iter().enumerate() {
        let text = js_trim(&COMMENT.replace(raw_line, "")).to_owned();
        if text.is_empty() {
            continue;
        }
        if let Some(header) = HEADER.captures(&text)
            && let Some(section_name) = header.get(1)
        {
            section = section_name.as_str().to_lowercase();
            active = false;
            continue;
        }
        let trimmed_start = raw_line.trim_start();
        let indent = raw_line.len() - trimmed_start.len();
        let mut value = text.clone();
        if !active || indent <= option_indent {
            let option = OPTION.captures(&text);
            let option_name = option
                .as_ref()
                .and_then(|found| found.get(1))
                .map(|value| value.as_str());
            active = is_runtime_option(name, &section, option_name);
            option_indent = indent;
            value = option
                .as_ref()
                .and_then(|found| found.get(2))
                .map(|value| value.as_str().to_owned())
                .unwrap_or_default();
        }
        if !active || value.is_empty() {
            continue;
        }
        let line = (index + 1) as f64;
        match name {
            IniFile::SetupCfg => {
                if let Some(first) = declarations.first_mut() {
                    first.value.push(',');
                    first.value.push_str(&value);
                } else {
                    declarations.extend(ini_declarations(path, name, line, &value, None));
                }
            }
            IniFile::ToxIni => {
                declarations.extend(ini_declarations(path, name, line, &value, None));
            }
        }
    }
    Ok(declarations)
}
