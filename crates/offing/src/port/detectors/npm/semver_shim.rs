//! Package-local subset of node-semver used by the npm detector.
//!
//! Mirrors the strict (non-loose) parsing, range normalization and range comparison of
//! node-semver for the syntax package manifests and Node rules use.

use crate::port::required::{CoreResult, JsError, js_trim};
use regex::Regex;
use std::sync::LazyLock;

const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;
const MAX_LENGTH: usize = 256;

static VERSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^v?([0-9]+)\.([0-9]+)\.([0-9]+)(?:-([0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*))?(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?$",
    )
    .expect("version")
});
static SPACES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").expect("spaces"));
static BUILD_STRIP: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*").expect("build strip"));
static STAR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?:<|>)?=?\s*\*").expect("star"));
static HYPHEN: LazyLock<Regex> = LazyLock::new(|| {
    let range = xrange_plain();
    Regex::new(&format!(r"^\s*({range})\s+-\s+({range})\s*$")).expect("hyphen")
});
static CARET: LazyLock<Regex> = LazyLock::new(|| {
    let range = xrange_plain();
    Regex::new(&format!(r"^\^{range}$")).expect("caret")
});
static TILDE: LazyLock<Regex> = LazyLock::new(|| {
    let range = xrange_plain();
    Regex::new(&format!(r"^~>?{range}$")).expect("tilde")
});
static XRANGE: LazyLock<Regex> = LazyLock::new(|| {
    let range = xrange_plain();
    Regex::new(&format!(r"^((?:<|>)?=?)\s*{range}$")).expect("xrange")
});

fn numeric_identifier() -> &'static str {
    r"(?:0|[1-9][0-9]*)"
}

fn prerelease_identifier() -> String {
    format!(r"(?:[0-9]*[A-Za-z-][0-9A-Za-z-]*|{})", numeric_identifier())
}

fn xrange_identifier() -> String {
    format!(r"(?:{}|x|X|\*)", numeric_identifier())
}

fn xrange_plain() -> String {
    let id = xrange_identifier();
    let pre = prerelease_identifier();
    format!(
        r"[v=\s]*({id})(?:\.({id})(?:\.({id})(?:-({pre}(?:\.{pre})*))?)?)?(?:\+([0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*))?"
    )
}

#[derive(Clone, Debug)]
enum PreId {
    Num { text: String, value: f64 },
    Text(String),
}

impl PartialEq for PreId {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Num { text: left, .. }, Self::Num { text: right, .. }) => left == right,
            (Self::Text(left), Self::Text(right)) => left == right,
            _ => false,
        }
    }
}

impl Eq for PreId {}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Version {
    major: u64,
    minor: u64,
    patch: u64,
    pre: Vec<PreId>,
}

fn valid_component(text: &str) -> bool {
    text == "0"
        || (!text.starts_with('0')
            && !text.is_empty()
            && text.chars().all(|character| character.is_ascii_digit()))
}

impl Version {
    fn parse(text: &str) -> Option<Self> {
        Self::parse_detailed(text).ok()
    }

    fn parse_detailed(text: &str) -> Result<Self, JsError> {
        if text.encode_utf16().count() > MAX_LENGTH {
            return Err(JsError::type_error(format!(
                "version is longer than {MAX_LENGTH} characters"
            )));
        }
        let invalid = || JsError::type_error(format!("Invalid Version: {text}"));
        let trimmed = js_trim(text);
        let found = VERSION.captures(trimmed).ok_or_else(invalid)?;
        let component = |index: usize, name: &str| -> Result<u64, JsError> {
            let raw = found
                .get(index)
                .map(|value| value.as_str())
                .ok_or_else(invalid)?;
            if !valid_component(raw) {
                return Err(invalid());
            }
            let number: u64 = raw
                .parse()
                .map_err(|_| JsError::type_error(format!("Invalid {name} version")))?;
            if number > MAX_SAFE_INTEGER {
                return Err(JsError::type_error(format!("Invalid {name} version")));
            }
            Ok(number)
        };
        let major = component(1, "major")?;
        let minor = component(2, "minor")?;
        let patch = component(3, "patch")?;
        let mut pre = Vec::new();
        if let Some(raw) = found.get(4) {
            for identifier in raw.as_str().split('.') {
                if identifier.is_empty() {
                    return Err(invalid());
                }
                if identifier
                    .chars()
                    .all(|character| character.is_ascii_digit())
                {
                    if !valid_component(identifier) {
                        return Err(invalid());
                    }
                    let value = identifier.parse::<f64>().unwrap_or(f64::INFINITY);
                    pre.push(PreId::Num {
                        text: identifier.to_owned(),
                        value,
                    });
                } else if identifier
                    .chars()
                    .all(|character| character.is_ascii_alphanumeric() || character == '-')
                {
                    pre.push(PreId::Text(identifier.to_owned()));
                } else {
                    return Err(invalid());
                }
            }
        }
        Ok(Self {
            major,
            minor,
            patch,
            pre,
        })
    }

    fn canonical(&self) -> String {
        let mut text = format!("{}.{}.{}", self.major, self.minor, self.patch);
        if !self.pre.is_empty() {
            text.push('-');
            let parts: Vec<String> = self
                .pre
                .iter()
                .map(|identifier| match identifier {
                    PreId::Num { text, .. } => text.clone(),
                    PreId::Text(text) => text.clone(),
                })
                .collect();
            text.push_str(&parts.join("."));
        }
        text
    }

    fn compare(&self, other: &Self) -> i32 {
        for (left, right) in [
            (self.major, other.major),
            (self.minor, other.minor),
            (self.patch, other.patch),
        ] {
            if left < right {
                return -1;
            }
            if left > right {
                return 1;
            }
        }
        self.compare_pre(other)
    }

    fn compare_pre(&self, other: &Self) -> i32 {
        if self.pre.is_empty() && other.pre.is_empty() {
            return 0;
        }
        if self.pre.is_empty() {
            return 1;
        }
        if other.pre.is_empty() {
            return -1;
        }
        for index in 0..self.pre.len().max(other.pre.len()) {
            let (Some(left), Some(right)) = (self.pre.get(index), other.pre.get(index)) else {
                return if self.pre.get(index).is_none() { -1 } else { 1 };
            };
            let difference = compare_pre_id(left, right);
            if difference != 0 {
                return difference;
            }
        }
        0
    }
}

fn compare_pre_id(left: &PreId, right: &PreId) -> i32 {
    match (left, right) {
        (PreId::Num { value: left, .. }, PreId::Num { value: right, .. }) => {
            if left == right {
                0
            } else if left < right {
                -1
            } else {
                1
            }
        }
        (PreId::Num { .. }, PreId::Text(_)) => -1,
        (PreId::Text(_), PreId::Num { .. }) => 1,
        (PreId::Text(left), PreId::Text(right)) => left.cmp(right) as i32,
    }
}

pub fn valid(version: &str) -> Option<String> {
    Version::parse(version).map(|version| version.canonical())
}

fn is_x(text: &str) -> bool {
    text.is_empty() || text == "x" || text == "X" || text == "*"
}

fn number(text: &str) -> u64 {
    text.parse().unwrap_or(0)
}

fn invalid_x_order(major: Option<&str>, minor: Option<&str>, patch: Option<&str>) -> bool {
    let is_major_x = major.is_none_or(is_x);
    let is_minor_x = minor.is_none_or(is_x);
    let is_patch_x = patch.is_none_or(is_x);
    (is_major_x && !is_minor_x) || (is_minor_x && patch.is_some() && !is_patch_x)
}

fn capture<'a>(found: &'a regex::Captures<'_>, index: usize) -> Option<&'a str> {
    found.get(index).map(|value| value.as_str())
}

fn replace_hyphen(group: &str) -> Option<String> {
    let found = HYPHEN.captures(group)?;
    let from = found.get(1)?.as_str();
    let to = found.get(7)?.as_str();
    let f_major = capture(&found, 2);
    let f_minor = capture(&found, 3);
    let f_patch = capture(&found, 4);
    let t_major = capture(&found, 8);
    let t_minor = capture(&found, 9);
    let t_patch = capture(&found, 10);
    let lower = if f_major.is_none_or(is_x) {
        String::new()
    } else if f_minor.is_none_or(is_x) {
        format!(">={}.0.0", f_major.unwrap_or("0"))
    } else if f_patch.is_none_or(is_x) {
        format!(">={}.{}.0", f_major.unwrap_or("0"), f_minor.unwrap_or("0"))
    } else {
        format!(">={from}")
    };
    let upper = if t_major.is_none_or(is_x) {
        String::new()
    } else if t_minor.is_none_or(is_x) {
        format!("<{}.0.0-0", number(t_major.unwrap_or("0")) + 1)
    } else if t_patch.is_none_or(is_x) {
        format!(
            "<{}.{}.0-0",
            t_major.unwrap_or("0"),
            number(t_minor.unwrap_or("0")) + 1
        )
    } else {
        format!("<={to}")
    };
    Some(format!("{lower} {upper}").trim().to_owned())
}

fn replace_caret(token: &str) -> String {
    let Some(found) = CARET.captures(token) else {
        return token.to_owned();
    };
    let Some(major) = capture(&found, 1) else {
        return token.to_owned();
    };
    let minor = capture(&found, 2);
    let patch = capture(&found, 3);
    let pre = capture(&found, 4);
    if is_x(major) {
        return String::new();
    }
    if minor.is_none_or(is_x) {
        return format!(">={major}.0.0 <{}.0.0-0", number(major) + 1);
    }
    let minor = minor.unwrap_or("0");
    if patch.is_none_or(is_x) {
        if major == "0" {
            return format!(">={major}.{minor}.0 <{major}.{}.0-0", number(minor) + 1);
        }
        return format!(">={major}.{minor}.0 <{}.0.0-0", number(major) + 1);
    }
    let patch = patch.unwrap_or("0");
    let lower = match pre {
        Some(pre) => format!(">={major}.{minor}.{patch}-{pre}"),
        None => format!(">={major}.{minor}.{patch}"),
    };
    if major == "0" && minor == "0" {
        return format!("{lower} <{major}.{minor}.{}-0", number(patch) + 1);
    }
    if major == "0" {
        return format!("{lower} <{major}.{}.0-0", number(minor) + 1);
    }
    format!("{lower} <{}.0.0-0", number(major) + 1)
}

fn replace_tilde(token: &str) -> String {
    let Some(found) = TILDE.captures(token) else {
        return token.to_owned();
    };
    let Some(major) = capture(&found, 1) else {
        return token.to_owned();
    };
    let minor = capture(&found, 2);
    let patch = capture(&found, 3);
    let pre = capture(&found, 4);
    if is_x(major) {
        return String::new();
    }
    if minor.is_none_or(is_x) {
        return format!(">={major}.0.0 <{}.0.0-0", number(major) + 1);
    }
    let minor = minor.unwrap_or("0");
    if patch.is_none_or(is_x) {
        return format!(">={major}.{minor}.0 <{major}.{}.0-0", number(minor) + 1);
    }
    let patch = patch.unwrap_or("0");
    let lower = match pre {
        Some(pre) => format!(">={major}.{minor}.{patch}-{pre}"),
        None => format!(">={major}.{minor}.{patch}"),
    };
    format!("{lower} <{major}.{}.0-0", number(minor) + 1)
}

fn replace_xrange(token: &str) -> String {
    let Some(found) = XRANGE.captures(token) else {
        return token.to_owned();
    };
    let major = capture(&found, 2);
    let minor = capture(&found, 3);
    let patch = capture(&found, 4);
    if invalid_x_order(major, minor, patch) {
        return token.to_owned();
    }
    let major = major.unwrap_or("");
    let major_x = is_x(major);
    let minor_x = major_x || minor.is_none_or(is_x);
    let patch_x = minor_x || patch.is_none_or(is_x);
    let any_x = patch_x;
    let mut operator = capture(&found, 1).unwrap_or("");
    if operator == "=" && any_x {
        operator = "";
    }
    if major_x {
        return if operator == ">" || operator == "<" {
            "<0.0.0-0".to_owned()
        } else {
            "*".to_owned()
        };
    }
    if !operator.is_empty() && any_x {
        let mut next_major = major.to_owned();
        let mut next_minor = if minor_x {
            "0".to_owned()
        } else {
            minor.unwrap_or("0").to_owned()
        };
        let mut op = operator.to_owned();
        if op == ">" {
            op = ">=".to_owned();
            if minor_x {
                next_major = (number(major) + 1).to_string();
                next_minor = "0".to_owned();
            } else {
                next_minor = (number(&next_minor) + 1).to_string();
            }
        } else if op == "<=" {
            op = "<".to_owned();
            if minor_x {
                next_major = (number(major) + 1).to_string();
                next_minor = "0".to_owned();
            } else {
                next_minor = (number(&next_minor) + 1).to_string();
            }
        }
        let prerelease = if op == "<" { "-0" } else { "" };
        return format!("{op}{next_major}.{next_minor}.0{prerelease}");
    }
    if minor_x {
        return format!(">={major}.0.0 <{}.0.0-0", number(major) + 1);
    }
    if patch_x {
        let minor = minor.unwrap_or("0");
        return format!(">={major}.{minor}.0 <{major}.{}.0-0", number(minor) + 1);
    }
    token.to_owned()
}

fn expand_token(token: &str) -> String {
    let caret = replace_caret(token);
    let tilde = replace_tilde(&caret);
    let range = replace_xrange(&tilde);
    STAR.replace(&range, "").into_owned()
}

fn looks_like_version_token(token: &str) -> bool {
    let rest = token.trim_start_matches(['v', '=']);
    rest.starts_with(|character: char| {
        character.is_ascii_digit() || matches!(character, 'x' | 'X' | '*')
    })
}

fn glue_tokens(group: &str) -> Vec<String> {
    let tokens: Vec<&str> = group.split(' ').filter(|token| !token.is_empty()).collect();
    let mut glued: Vec<String> = Vec::new();
    let mut index = 0;
    while index < tokens.len() {
        let token = tokens[index];
        let operator = matches!(token, ">" | ">=" | "<" | "<=" | "=" | "~" | "~>" | "^");
        let requires_version = matches!(token, ">" | ">=" | "<" | "<=" | "=");
        if operator
            && let Some(next) = tokens.get(index + 1)
            && (!requires_version || looks_like_version_token(next))
        {
            let prefix = if token == "~>" { "~" } else { token };
            glued.push(format!("{prefix}{next}"));
            index += 2;
            continue;
        }
        glued.push(token.to_owned());
        index += 1;
    }
    glued
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Operator {
    None,
    Gt,
    Gte,
    Lt,
    Lte,
}

impl Operator {
    fn text(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Gt => ">",
            Self::Gte => ">=",
            Self::Lt => "<",
            Self::Lte => "<=",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Comparator {
    operator: Operator,
    version: Option<Version>,
}

impl Comparator {
    fn is_any(&self) -> bool {
        self.version.is_none()
    }

    fn value(&self) -> String {
        match &self.version {
            Some(version) => format!("{}{}", self.operator.text(), version.canonical()),
            None => String::new(),
        }
    }

    fn is_null_set(&self) -> bool {
        self.value() == "<0.0.0-0"
    }

    fn test(&self, version: &Version) -> bool {
        let Some(other) = &self.version else {
            return true;
        };
        let order = version.compare(other);
        match self.operator {
            Operator::None => order == 0,
            Operator::Gt => order > 0,
            Operator::Gte => order >= 0,
            Operator::Lt => order < 0,
            Operator::Lte => order <= 0,
        }
    }

    fn intersects(&self, other: &Self) -> bool {
        if self.operator == Operator::None {
            if self.is_any() {
                return true;
            }
            let Some(version) = &self.version else {
                return true;
            };
            return test_set(std::slice::from_ref(other), version);
        }
        if other.operator == Operator::None {
            if other.is_any() {
                return true;
            }
            let Some(version) = &other.version else {
                return true;
            };
            return test_set(std::slice::from_ref(self), version);
        }
        if self.value().starts_with("<0.0.0") || other.value().starts_with("<0.0.0") {
            return false;
        }
        let this_comparison = self.operator.text();
        let other_comparison = other.operator.text();
        if this_comparison.starts_with('>') && other_comparison.starts_with('>') {
            return true;
        }
        if this_comparison.starts_with('<') && other_comparison.starts_with('<') {
            return true;
        }
        let (Some(left), Some(right)) = (&self.version, &other.version) else {
            return false;
        };
        if left == right && this_comparison.contains('=') && other_comparison.contains('=') {
            return true;
        }
        let order = left.compare(right);
        if order < 0 && this_comparison.starts_with('>') && other_comparison.starts_with('<') {
            return true;
        }
        if order > 0 && this_comparison.starts_with('<') && other_comparison.starts_with('>') {
            return true;
        }
        false
    }
}

fn parse_comparator(token: &str) -> CoreResult<Comparator> {
    let token = token.trim();
    if token.is_empty() {
        return Ok(Comparator {
            operator: Operator::None,
            version: None,
        });
    }
    let (operator, rest) = if let Some(rest) = token.strip_prefix(">=") {
        (Operator::Gte, rest)
    } else if let Some(rest) = token.strip_prefix("<=") {
        (Operator::Lte, rest)
    } else if let Some(rest) = token.strip_prefix('>') {
        (Operator::Gt, rest)
    } else if let Some(rest) = token.strip_prefix('<') {
        (Operator::Lt, rest)
    } else if let Some(rest) = token.strip_prefix('=') {
        (Operator::None, rest)
    } else {
        (Operator::None, token)
    };
    let version = Version::parse_detailed(rest.trim()).map_err(|error| {
        if error.message.starts_with("Invalid Version:")
            || error.message.starts_with("version is longer than")
        {
            JsError::type_error(format!("Invalid comparator: {token}"))
        } else {
            error
        }
    })?;
    Ok(Comparator {
        operator,
        version: Some(version),
    })
}

fn parse_group(group: &str) -> CoreResult<Vec<Comparator>> {
    if group.trim().is_empty() {
        return Ok(vec![Comparator {
            operator: Operator::None,
            version: None,
        }]);
    }
    let replaced = BUILD_STRIP.replace_all(group, "").into_owned();
    let expanded = if let Some(hyphen) = replace_hyphen(&replaced) {
        hyphen
    } else {
        glue_tokens(&replaced)
            .into_iter()
            .flat_map(|token| {
                let expanded = expand_token(&token);
                expanded
                    .split_whitespace()
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    let pieces: Vec<String> = expanded
        .split_whitespace()
        .map(|piece| {
            if piece == ">=0.0.0" {
                String::new()
            } else {
                piece.to_owned()
            }
        })
        .collect();
    let tokens: Vec<String> = if pieces.is_empty() {
        vec![String::new()]
    } else {
        pieces
            .into_iter()
            .map(|piece| {
                let trimmed = piece.trim();
                if trimmed.is_empty() {
                    String::new()
                } else {
                    trimmed.to_owned()
                }
            })
            .collect()
    };
    let mut comparators = Vec::new();
    let mut null_set = None;
    let mut seen = std::collections::HashSet::new();
    for token in tokens {
        let comparator = parse_comparator(&token)?;
        if comparator.is_null_set() {
            if null_set.is_none() {
                null_set = Some(comparator);
            }
            continue;
        }
        let value = comparator.value();
        if seen.insert(value) {
            comparators.push(comparator);
        }
    }
    if let Some(comparator) = null_set {
        return Ok(vec![comparator]);
    }
    if comparators.len() > 1 {
        comparators.retain(|comparator| !comparator.is_any());
    }
    Ok(comparators)
}

struct Range {
    set: Vec<Vec<Comparator>>,
}

impl Range {
    fn parse_detailed(range: &str) -> CoreResult<Self> {
        let raw = SPACES.replace_all(js_trim(range), " ").into_owned();
        let mut set: Vec<Vec<Comparator>> = Vec::new();
        for group in raw.split("||") {
            let comparators = parse_group(group.trim())?;
            if !comparators.is_empty() {
                set.push(comparators);
            }
        }
        if set.is_empty() {
            return Err(JsError::type_error(format!("Invalid SemVer Range: {raw}")));
        }
        if set.len() > 1 {
            let first = set[0].clone();
            let mut filtered: Vec<Vec<Comparator>> = set
                .into_iter()
                .filter(|group| !group.first().is_some_and(Comparator::is_null_set))
                .collect();
            if filtered.is_empty() {
                set = vec![first];
            } else {
                if filtered.len() > 1
                    && let Some(any) = filtered
                        .iter()
                        .find(|group| group.len() == 1 && group[0].is_any())
                        .cloned()
                {
                    filtered = vec![any];
                }
                set = filtered;
            }
        }
        Ok(Self { set })
    }

    fn parse(range: &str) -> Option<Self> {
        Self::parse_detailed(range).ok()
    }

    fn canonical(&self) -> String {
        self.set
            .iter()
            .map(|group| {
                group
                    .iter()
                    .map(Comparator::value)
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect::<Vec<_>>()
            .join("||")
    }

    fn test(&self, version: &Version) -> bool {
        self.set.iter().any(|group| test_set(group, version))
    }

    fn intersects(&self, other: &Self) -> bool {
        self.set.iter().any(|this_set| {
            is_satisfiable(this_set)
                && other.set.iter().any(|other_set| {
                    is_satisfiable(other_set)
                        && this_set
                            .iter()
                            .all(|this| other_set.iter().all(|other| this.intersects(other)))
                })
        })
    }
}

fn test_set(group: &[Comparator], version: &Version) -> bool {
    if !group.iter().all(|comparator| comparator.test(version)) {
        return false;
    }
    if version.pre.is_empty() {
        return true;
    }
    group.iter().any(|comparator| {
        let Some(allowed) = &comparator.version else {
            return false;
        };
        !allowed.pre.is_empty()
            && allowed.major == version.major
            && allowed.minor == version.minor
            && allowed.patch == version.patch
    })
}

fn is_satisfiable(group: &[Comparator]) -> bool {
    let mut remaining = group.to_vec();
    let Some(mut test) = remaining.pop() else {
        return false;
    };
    let mut result = true;
    while result && !remaining.is_empty() {
        result = remaining.iter().all(|other| test.intersects(other));
        match remaining.pop() {
            Some(next) => test = next,
            None => break,
        }
    }
    result
}

pub fn valid_range(range: &str) -> Option<String> {
    let parsed = Range::parse(range)?;
    let canonical = parsed.canonical();
    Some(if canonical.is_empty() {
        "*".to_owned()
    } else {
        canonical
    })
}

pub fn satisfies(version: &str, range: &str) -> bool {
    let (Some(version), Some(range)) = (Version::parse(version), Range::parse(range)) else {
        return false;
    };
    range.test(&version)
}

pub fn valid_range_is_valid(range: &str) -> bool {
    valid_range(range).is_some()
}

pub fn compare(left: &str, right: &str) -> CoreResult<i32> {
    let left = Version::parse_detailed(left)?;
    let right = Version::parse_detailed(right)?;
    Ok(left.compare(&right))
}

pub fn min_version(range: &str) -> CoreResult<Option<String>> {
    let range = Range::parse_detailed(range)?;
    let zero = Version {
        major: 0,
        minor: 0,
        patch: 0,
        pre: Vec::new(),
    };
    if range.test(&zero) {
        return Ok(Some(zero.canonical()));
    }
    let zero_pre = Version {
        pre: vec![PreId::Num {
            text: "0".to_owned(),
            value: 0.0,
        }],
        ..zero
    };
    if range.test(&zero_pre) {
        return Ok(Some(zero_pre.canonical()));
    }
    let mut minimum: Option<Version> = None;
    for group in &range.set {
        let mut set_minimum: Option<Version> = None;
        for comparator in group {
            let Some(version) = &comparator.version else {
                continue;
            };
            let mut candidate = version.clone();
            match comparator.operator {
                Operator::Gt => {
                    if candidate.pre.is_empty() {
                        candidate.patch += 1;
                    } else {
                        candidate.pre.push(PreId::Num {
                            text: "0".to_owned(),
                            value: 0.0,
                        });
                    }
                    if set_minimum
                        .as_ref()
                        .is_none_or(|current| candidate.compare(current) > 0)
                    {
                        set_minimum = Some(candidate);
                    }
                }
                Operator::None | Operator::Gte => {
                    if set_minimum
                        .as_ref()
                        .is_none_or(|current| candidate.compare(current) > 0)
                    {
                        set_minimum = Some(candidate);
                    }
                }
                Operator::Lt | Operator::Lte => {}
            }
        }
        if let Some(set_minimum) = set_minimum
            && minimum
                .as_ref()
                .is_none_or(|current| current.compare(&set_minimum) > 0)
        {
            minimum = Some(set_minimum);
        }
    }
    Ok(minimum
        .filter(|version| range.test(version))
        .map(|version| version.canonical()))
}

pub fn min_version_major(range: &str) -> Option<u64> {
    let version = min_version(range).ok().flatten()?;
    let mut parts = version.split(['.', '-']);
    let major = parts.next()?.parse::<u64>().ok()?;
    Some(major)
}

pub fn intersects(left: &str, right: &str) -> CoreResult<bool> {
    let left = Range::parse_detailed(left)?;
    let right = Range::parse_detailed(right)?;
    Ok(left.intersects(&right))
}
