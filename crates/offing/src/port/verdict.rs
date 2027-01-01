//! Port of `src/verdict.ts`.

use std::cmp::Ordering;
use std::sync::LazyLock;

use indexmap::IndexMap;
use regex::Regex;
use serde_json::{Map, Value};

use crate::port::required::{CoreResult, JsError, js_number, js_trim};

const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;

fn ebb_error(error: velella_ebb::errors::EbbError) -> JsError {
    let code = error.code.as_str();
    let name = match code {
        "invalid-version" => "VersError",
        "invalid-purl" => "PurlError",
        _ => "EbbError",
    };
    JsError::new(name, error.message).with_code(code)
}

const XRANGE_PRERELEASE: &str =
    r"(?:[0-9]*[A-Za-z-][0-9A-Za-z-]*|[0-9]+)(?:\.(?:[0-9]*[A-Za-z-][0-9A-Za-z-]*|[0-9]+))*";
const XRANGE_BUILD: &str = r"(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?";

fn xrange_body() -> String {
    format!(
        r"[v=\s]*([0-9]+|[xX*])(?:\.([0-9]+|[xX*])(?:\.([0-9]+|[xX*])(?:-?(({XRANGE_PRERELEASE})))?{XRANGE_BUILD})?)?"
    )
}

static XRANGE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(r"^((?:<|>)?=?)\s*{}$", xrange_body())).expect("xrange regex")
});
static XRANGE_PLAIN_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!("^{}$", xrange_body())).expect("xrange plain regex"));
static TILDE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!("^~>?{}$", xrange_body())).expect("tilde regex"));
static CARET_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"^\^{}$", xrange_body())).expect("caret regex"));
static LOOSE_SEMVER_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"^[v=\s]*([0-9]+)\.([0-9]+)\.([0-9]+)(?:-?(({XRANGE_PRERELEASE})))?{XRANGE_BUILD}$"
    ))
    .expect("loose semver regex")
});
static BUILD_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*").expect("build regex"));
static HYPHEN_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*(.+?)\s+-\s+(.+?)\s*$").expect("hyphen regex"));
static OPERATOR_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^((?:<|>)?=?)(.*)$").expect("operator regex"));
static TILDE_TRIM_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\s*~>?)\s+").expect("tilde trim regex"));
static CARET_TRIM_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\s*\^)\s+").expect("caret trim regex"));
static COMPARATOR_WS_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?P<op><=?|>=?|=)\s+(?P<ver>[v=]*[0-9xX*]\S*)").expect("comparator ws regex")
});
static STAR_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:<|>)?=?\s*\*").expect("star regex"));
static GTE0_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*>=\s*0\.0\.0\s*$").expect("gte0 regex"));

fn js_space(character: char) -> bool {
    matches!(
        character,
        '\t' | '\n' | '\u{000b}' | '\u{000c}' | '\r' | ' ' | '\u{00a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}

fn collapse_ws(value: &str) -> String {
    let trimmed = js_trim(value);
    let mut out = String::with_capacity(trimmed.len());
    let mut space = false;
    for character in trimmed.chars() {
        if js_space(character) {
            if !space {
                out.push(' ');
                space = true;
            }
        } else {
            space = false;
            out.push(character);
        }
    }
    out
}

fn split_ws(value: &str) -> Vec<String> {
    if value.is_empty() {
        return vec![String::new()];
    }
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut has_current = false;
    for character in value.chars() {
        if js_space(character) {
            if has_current {
                parts.push(std::mem::take(&mut current));
                has_current = false;
            }
        } else {
            has_current = true;
            current.push(character);
        }
    }
    if has_current {
        parts.push(current);
    }
    if parts.is_empty() {
        parts.push(String::new());
    }
    parts
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Identifier {
    Number(u64),
    Text(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SemVer {
    major: u64,
    minor: u64,
    patch: u64,
    prerelease: Vec<Identifier>,
}

impl SemVer {
    fn version_string(&self) -> String {
        let mut text = format!("{}.{}.{}", self.major, self.minor, self.patch);
        if !self.prerelease.is_empty() {
            text.push('-');
            for (index, identifier) in self.prerelease.iter().enumerate() {
                if index > 0 {
                    text.push('.');
                }
                match identifier {
                    Identifier::Number(number) => text.push_str(&number.to_string()),
                    Identifier::Text(text_part) => text.push_str(text_part),
                }
            }
        }
        text
    }
}

fn compare_identifiers(left: &Identifier, right: &Identifier) -> Ordering {
    match (left, right) {
        (Identifier::Number(left), Identifier::Number(right)) => left.cmp(right),
        (Identifier::Number(_), Identifier::Text(_)) => Ordering::Less,
        (Identifier::Text(_), Identifier::Number(_)) => Ordering::Greater,
        (Identifier::Text(left), Identifier::Text(right)) => {
            left.encode_utf16().cmp(right.encode_utf16())
        }
    }
}

fn compare_semver(left: &SemVer, right: &SemVer) -> Ordering {
    left.major
        .cmp(&right.major)
        .then_with(|| left.minor.cmp(&right.minor))
        .then_with(|| left.patch.cmp(&right.patch))
        .then_with(
            || match (left.prerelease.is_empty(), right.prerelease.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => {
                    for (left_id, right_id) in left.prerelease.iter().zip(&right.prerelease) {
                        let order = compare_identifiers(left_id, right_id);
                        if order != Ordering::Equal {
                            return order;
                        }
                    }
                    left.prerelease.len().cmp(&right.prerelease.len())
                }
            },
        )
}

fn parse_number(text: &str) -> Option<u64> {
    let value = text.parse::<u64>().ok()?;
    (value <= MAX_SAFE_INTEGER).then_some(value)
}

fn parse_loose_semver(text: &str) -> Option<SemVer> {
    let captures = LOOSE_SEMVER_RE.captures(text)?;
    let major = parse_number(&captures[1])?;
    let minor = parse_number(&captures[2])?;
    let patch = parse_number(&captures[3])?;
    let prerelease = match captures.get(4).map(|group| group.as_str()) {
        Some(raw) if !raw.is_empty() => raw
            .split('.')
            .map(|part| {
                if !part.is_empty()
                    && part.bytes().all(|byte| byte.is_ascii_digit())
                    && let Ok(number) = part.parse::<u64>()
                    && number < MAX_SAFE_INTEGER
                {
                    return Identifier::Number(number);
                }
                Identifier::Text(part.to_owned())
            })
            .collect(),
        _ => Vec::new(),
    };
    Some(SemVer {
        major,
        minor,
        patch,
        prerelease,
    })
}

#[derive(Clone, Debug)]
struct Comparator {
    operator: String,
    semver: Option<SemVer>,
    value: String,
}

impl Comparator {
    fn any() -> Self {
        Self {
            operator: String::new(),
            semver: None,
            value: String::new(),
        }
    }

    fn parse(comp: &str) -> Option<Self> {
        let trimmed = js_trim(comp);
        if trimmed.is_empty() {
            return Some(Self::any());
        }
        let captures = OPERATOR_RE.captures(trimmed)?;
        let mut operator = captures
            .get(1)
            .map_or("", |group| group.as_str())
            .to_owned();
        let rest = captures.get(2).map_or("", |group| group.as_str());
        let semver = parse_loose_semver(rest)?;
        if operator == "=" {
            operator.clear();
        }
        let value = format!("{}{}", operator, semver.version_string());
        Some(Self {
            operator,
            semver: Some(semver),
            value,
        })
    }
}

fn is_x(value: Option<&str>) -> bool {
    match value {
        None => true,
        Some(text) => text.is_empty() || text.eq_ignore_ascii_case("x") || text == "*",
    }
}

fn plus_one(text: &str) -> String {
    let value = text.parse::<f64>().unwrap_or(0.0) + 1.0;
    js_number(value)
}

fn replace_tilde(comp: &str) -> String {
    let Some(captures) = TILDE_RE.captures(comp) else {
        return comp.to_owned();
    };
    let major = captures.get(1).map(|group| group.as_str());
    let minor = captures.get(2).map(|group| group.as_str());
    let patch = captures.get(3).map(|group| group.as_str());
    let prerelease = captures.get(4).map(|group| group.as_str());
    if is_x(major) {
        return String::new();
    }
    let major = major.unwrap_or_default();
    if is_x(minor) {
        return format!(">={major}.0.0 <{}.0.0-0", plus_one(major));
    }
    let minor = minor.unwrap_or_default();
    if is_x(patch) {
        return format!(">={major}.{minor}.0 <{major}.{}.0-0", plus_one(minor));
    }
    let patch = patch.unwrap_or_default();
    if let Some(prerelease) = prerelease.filter(|value| !value.is_empty()) {
        return format!(
            ">={major}.{minor}.{patch}-{prerelease} <{major}.{}.0-0",
            plus_one(minor)
        );
    }
    format!(">={major}.{minor}.{patch} <{major}.{}.0-0", plus_one(minor))
}

fn replace_tildes(comp: &str) -> String {
    split_ws(js_trim(comp))
        .iter()
        .map(|part| replace_tilde(part))
        .collect::<Vec<_>>()
        .join(" ")
}

fn replace_caret(comp: &str) -> String {
    let Some(captures) = CARET_RE.captures(comp) else {
        return comp.to_owned();
    };
    let major = captures.get(1).map(|group| group.as_str());
    let minor = captures.get(2).map(|group| group.as_str());
    let patch = captures.get(3).map(|group| group.as_str());
    let prerelease = captures.get(4).map(|group| group.as_str());
    if is_x(major) {
        return String::new();
    }
    let major = major.unwrap_or_default();
    if is_x(minor) {
        return format!(">={major}.0.0 <{}.0.0-0", plus_one(major));
    }
    let minor = minor.unwrap_or_default();
    if is_x(patch) {
        if major == "0" {
            return format!(">={major}.{minor}.0 <{major}.{}.0-0", plus_one(minor));
        }
        return format!(">={major}.{minor}.0 <{}.0.0-0", plus_one(major));
    }
    let patch = patch.unwrap_or_default();
    if let Some(prerelease) = prerelease.filter(|value| !value.is_empty()) {
        if major == "0" {
            if minor == "0" {
                return format!(
                    ">={major}.{minor}.{patch}-{prerelease} <{major}.{minor}.{}-0",
                    plus_one(patch)
                );
            }
            return format!(
                ">={major}.{minor}.{patch}-{prerelease} <{major}.{}.0-0",
                plus_one(minor)
            );
        }
        return format!(
            ">={major}.{minor}.{patch}-{prerelease} <{}.0.0-0",
            plus_one(major)
        );
    }
    if major == "0" {
        if minor == "0" {
            return format!(
                ">={major}.{minor}.{patch} <{major}.{minor}.{}-0",
                plus_one(patch)
            );
        }
        return format!(">={major}.{minor}.{patch} <{major}.{}.0-0", plus_one(minor));
    }
    format!(">={major}.{minor}.{patch} <{}.0.0-0", plus_one(major))
}

fn replace_carets(comp: &str) -> String {
    split_ws(js_trim(comp))
        .iter()
        .map(|part| replace_caret(part))
        .collect::<Vec<_>>()
        .join(" ")
}

fn replace_xrange(comp: &str) -> String {
    let comp = js_trim(comp);
    let Some(captures) = XRANGE_RE.captures(comp) else {
        return comp.to_owned();
    };
    let mut gtlt = captures
        .get(1)
        .map_or("", |group| group.as_str())
        .to_owned();
    let major_raw = captures.get(2).map(|group| group.as_str());
    let minor_raw = captures.get(3).map(|group| group.as_str());
    let patch_raw = captures.get(4).map(|group| group.as_str());
    let major = major_raw.unwrap_or_default();
    let minor = minor_raw.unwrap_or_default();
    if (is_x(major_raw) && !is_x(minor_raw))
        || (is_x(minor_raw) && patch_raw.is_some() && !is_x(patch_raw))
    {
        return comp.to_owned();
    }
    let x_major = is_x(major_raw);
    let x_minor = x_major || is_x(minor_raw);
    let x_patch = x_minor || is_x(patch_raw);
    let any_x = x_patch;
    if gtlt == "=" && any_x {
        gtlt.clear();
    }
    if x_major {
        return if gtlt == ">" || gtlt == "<" {
            "<0.0.0-0".to_owned()
        } else {
            "*".to_owned()
        };
    }
    if !gtlt.is_empty() && any_x {
        let mut major_out = major.to_owned();
        let mut minor_out = if x_minor {
            "0".to_owned()
        } else {
            minor.to_owned()
        };
        let mut patch_out = "0".to_owned();
        if gtlt == ">" {
            gtlt = ">=".to_owned();
            if x_minor {
                major_out = plus_one(major);
                minor_out = "0".to_owned();
                patch_out = "0".to_owned();
            } else {
                minor_out = plus_one(minor);
                patch_out = "0".to_owned();
            }
        } else if gtlt == "<=" {
            gtlt = "<".to_owned();
            if x_minor {
                major_out = plus_one(major);
            } else {
                minor_out = plus_one(minor);
            }
        }
        let prerelease = if gtlt == "<" { "-0" } else { "" };
        return format!("{gtlt}{major_out}.{minor_out}.{patch_out}{prerelease}");
    }
    if x_minor {
        return format!(">={major}.0.0 <{}.0.0-0", plus_one(major));
    }
    if x_patch {
        return format!(">={major}.{minor}.0 <{major}.{}.0-0", plus_one(minor));
    }
    comp.to_owned()
}

fn replace_xranges(comp: &str) -> String {
    split_ws(comp)
        .iter()
        .map(|part| replace_xrange(part))
        .collect::<Vec<_>>()
        .join(" ")
}

fn replace_stars(comp: &str) -> String {
    STAR_RE.replacen(js_trim(comp), 1, "").into_owned()
}

fn replace_gte0(comp: &str) -> String {
    let trimmed = js_trim(comp);
    if GTE0_RE.is_match(trimmed) {
        String::new()
    } else {
        trimmed.to_owned()
    }
}

fn parse_comparator_token(comp: &str) -> String {
    let stripped = BUILD_RE.replace_all(comp, "");
    let carets = replace_carets(&stripped);
    let tildes = replace_tildes(&carets);
    let xranges = replace_xranges(&tildes);
    replace_stars(&xranges)
}

type HyphenSide = (
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    String,
);

fn hyphen_side(text: &str) -> Option<HyphenSide> {
    let captures = XRANGE_PLAIN_RE.captures(text)?;
    Some((
        captures.get(1).map(|group| group.as_str().to_owned()),
        captures.get(2).map(|group| group.as_str().to_owned()),
        captures.get(3).map(|group| group.as_str().to_owned()),
        captures.get(4).map(|group| group.as_str().to_owned()),
        text.trim().to_owned(),
    ))
}

fn hyphen_replace(range: &str) -> String {
    let Some(captures) = HYPHEN_RE.captures(range) else {
        return range.to_owned();
    };
    let left_text = captures.get(1).map_or("", |group| group.as_str());
    let right_text = captures.get(2).map_or("", |group| group.as_str());
    let Some((f_major, f_minor, f_patch, _f_prerelease, left_raw)) = hyphen_side(left_text) else {
        return range.to_owned();
    };
    let Some((t_major, t_minor, t_patch, _t_prerelease, right_raw)) = hyphen_side(right_text)
    else {
        return range.to_owned();
    };
    let from = if is_x(f_major.as_deref()) {
        String::new()
    } else if is_x(f_minor.as_deref()) {
        format!(">={}.0.0", f_major.unwrap_or_default())
    } else if is_x(f_patch.as_deref()) {
        format!(
            ">={}.{}.0",
            f_major.unwrap_or_default(),
            f_minor.unwrap_or_default()
        )
    } else {
        format!(">={left_raw}")
    };
    let to = if is_x(t_major.as_deref()) {
        String::new()
    } else if is_x(t_minor.as_deref()) {
        format!("<{}.0.0-0", plus_one(&t_major.unwrap_or_default()))
    } else if is_x(t_patch.as_deref()) {
        format!(
            "<{}.{}.0-0",
            t_major.unwrap_or_default(),
            plus_one(&t_minor.unwrap_or_default())
        )
    } else {
        format!("<={right_raw}")
    };
    format!("{from} {to}").trim().to_owned()
}

fn trim_comparator_whitespace(range: &str) -> String {
    COMPARATOR_WS_RE
        .replace_all(range, "${op}${ver}")
        .into_owned()
}

fn is_null_set(comparator: &Comparator) -> bool {
    comparator.value == "<0.0.0-0"
}

fn is_any(comparator: &Comparator) -> bool {
    comparator.value.is_empty()
}

fn parse_range_part(range: &str) -> Vec<Comparator> {
    let stripped = BUILD_RE.replace_all(range, "");
    let hyphenated = hyphen_replace(&stripped);
    let trimmed = trim_comparator_whitespace(&hyphenated);
    let tildes = TILDE_TRIM_RE.replace_all(&trimmed, "${1}~");
    let carets = CARET_TRIM_RE.replace_all(&tildes, "${1}^");
    let joined = carets
        .split(' ')
        .map(parse_comparator_token)
        .collect::<Vec<_>>()
        .join(" ");
    let mut range_list: Vec<String> = split_ws(&joined)
        .into_iter()
        .map(|comp| replace_gte0(&comp))
        .collect();
    range_list.retain(|comp| Comparator::parse(comp).is_some());
    let mut range_map: IndexMap<String, Comparator> = IndexMap::new();
    for comp in range_list {
        let Some(comparator) = Comparator::parse(&comp) else {
            continue;
        };
        if is_null_set(&comparator) {
            return vec![comparator];
        }
        range_map
            .entry(comparator.value.clone())
            .or_insert(comparator);
    }
    if range_map.len() > 1 && range_map.contains_key("") {
        range_map.shift_remove("");
    }
    range_map.into_values().collect()
}

fn parse_range(range: &str) -> CoreResult<Vec<Vec<Comparator>>> {
    let raw = collapse_ws(range);
    let mut sets: Vec<Vec<Comparator>> = raw
        .split("||")
        .map(|part| parse_range_part(js_trim(part)))
        .filter(|set| !set.is_empty())
        .collect();
    if sets.is_empty() {
        return Err(JsError::type_error(format!("Invalid SemVer Range: {raw}")));
    }
    if sets.len() > 1 {
        let first = sets[0].clone();
        sets.retain(|set| !is_null_set(&set[0]));
        if sets.is_empty() {
            sets = vec![first];
        } else if sets.len() > 1 {
            for set in &sets {
                if set.len() == 1 && is_any(&set[0]) {
                    sets = vec![set.clone()];
                    break;
                }
            }
        }
    }
    Ok(sets)
}

fn comparator_test(comparator: &Comparator, version: &SemVer) -> bool {
    let Some(target) = &comparator.semver else {
        return true;
    };
    let order = compare_semver(version, target);
    match comparator.operator.as_str() {
        "" => order == Ordering::Equal,
        ">" => order == Ordering::Greater,
        ">=" => order != Ordering::Less,
        "<" => order == Ordering::Less,
        "<=" => order != Ordering::Greater,
        _ => false,
    }
}

fn range_test(set: &[Comparator], version: &SemVer) -> bool {
    for comparator in set {
        if !comparator_test(comparator, version) {
            return false;
        }
    }
    if !version.prerelease.is_empty() {
        for comparator in set {
            let Some(target) = &comparator.semver else {
                continue;
            };
            if !target.prerelease.is_empty()
                && target.major == version.major
                && target.minor == version.minor
                && target.patch == version.patch
            {
                return true;
            }
        }
        return false;
    }
    true
}

fn min_version(set: &[Comparator]) -> Option<SemVer> {
    let zero = SemVer {
        major: 0,
        minor: 0,
        patch: 0,
        prerelease: Vec::new(),
    };
    if range_test(set, &zero) {
        return Some(zero);
    }
    let zero_pre = SemVer {
        major: 0,
        minor: 0,
        patch: 0,
        prerelease: vec![Identifier::Number(0)],
    };
    if range_test(set, &zero_pre) {
        return Some(zero_pre);
    }
    let mut minver: Option<SemVer> = None;
    let mut set_min: Option<SemVer> = None;
    for comparator in set {
        let Some(semver) = &comparator.semver else {
            continue;
        };
        let mut compver = semver.clone();
        match comparator.operator.as_str() {
            ">" => {
                if compver.prerelease.is_empty() {
                    compver.patch = compver.patch.saturating_add(1);
                } else {
                    compver.prerelease.push(Identifier::Number(0));
                }
                if set_min
                    .as_ref()
                    .is_none_or(|existing| compare_semver(&compver, existing) == Ordering::Greater)
                {
                    set_min = Some(compver);
                }
            }
            "" | ">=" => {
                if set_min
                    .as_ref()
                    .is_none_or(|existing| compare_semver(&compver, existing) == Ordering::Greater)
                {
                    set_min = Some(compver);
                }
            }
            "<" | "<=" => {}
            _ => {}
        }
    }
    if let Some(set_min) = set_min
        && minver
            .as_ref()
            .is_none_or(|existing| compare_semver(existing, &set_min) == Ordering::Greater)
    {
        minver = Some(set_min);
    }
    if let Some(candidate) = &minver
        && range_test(set, candidate)
    {
        return minver;
    }
    None
}

/// ```typescript
/// versRanges(range: string, scheme: string): string[]
/// ```
pub fn vers_ranges(range: &str, scheme: &str) -> CoreResult<Vec<String>> {
    let sets = parse_range(range)?;
    let mut result = Vec::new();
    for set in sets {
        if min_version(&set).is_none() {
            continue;
        }
        let bounds: Vec<&Comparator> = set
            .iter()
            .filter(|comparator| !comparator.value.is_empty())
            .collect();
        let mut sorted = bounds.clone();
        sorted.sort_by(|left, right| match (&left.semver, &right.semver) {
            (Some(left), Some(right)) => compare_semver(left, right),
            _ => Ordering::Equal,
        });
        let exact = bounds
            .iter()
            .find(|comparator| comparator.operator.is_empty());
        let lower = sorted
            .iter()
            .rev()
            .find(|comparator| comparator.operator.starts_with('>'))
            .copied();
        let upper = sorted
            .iter()
            .find(|comparator| comparator.operator.starts_with('<'))
            .copied();
        if let Some(exact) = exact {
            if let Some(semver) = &exact.semver {
                result.push(format!("vers:{scheme}/{}", semver.version_string()));
            }
            continue;
        }
        if let (Some(lower), Some(upper)) = (lower, upper)
            && let (Some(left), Some(right)) = (&lower.semver, &upper.semver)
            && compare_semver(left, right) == Ordering::Equal
        {
            result.push(format!("vers:{scheme}/{}", left.version_string()));
            continue;
        }
        let mut constraints = Vec::new();
        for item in [lower, upper].into_iter().flatten() {
            if let Some(semver) = &item.semver {
                constraints.push(format!("{}{}", item.operator, semver.version_string()));
            }
        }
        let body = if constraints.is_empty() {
            "*".to_owned()
        } else {
            constraints.join("|")
        };
        result.push(format!("vers:{scheme}/{body}"));
    }
    Ok(result)
}

fn fill_rule_defaults(value: &Value) -> Value {
    let mut map = value.as_object().cloned().unwrap_or_default();
    let ensure = |map: &mut Map<String, Value>, key: &str, fallback: Value| {
        if !map.contains_key(key) {
            map.insert(key.to_owned(), fallback);
        }
    };
    ensure(&mut map, "id", Value::String(String::new()));
    ensure(&mut map, "ecosystem", Value::String(String::new()));
    ensure(&mut map, "purl", Value::String(String::new()));
    ensure(&mut map, "vers", Value::String(String::new()));
    ensure(&mut map, "event", Value::String("end-of-life".into()));
    ensure(&mut map, "title", Value::String(String::new()));
    ensure(&mut map, "summary", Value::String(String::new()));
    ensure(&mut map, "severity", Value::String("info".into()));
    ensure(&mut map, "sources", Value::Array(Vec::new()));
    let provenance = map
        .entry("provenance".to_owned())
        .or_insert_with(|| Value::Object(Map::new()));
    if let Value::Object(provenance) = provenance {
        ensure(provenance, "observedAt", Value::String(String::new()));
        ensure(provenance, "reviewedAt", Value::String(String::new()));
        ensure(provenance, "reviewer", Value::String(String::new()));
        ensure(provenance, "method", Value::String("manual".into()));
    } else {
        *provenance = Value::Object(Map::from_iter([
            ("observedAt".into(), Value::String(String::new())),
            ("reviewedAt".into(), Value::String(String::new())),
            ("reviewer".into(), Value::String(String::new())),
            ("method".into(), Value::String("manual".into())),
        ]));
    }
    Value::Object(map)
}

fn parse_rule(value: &Value) -> CoreResult<std::sync::Arc<velella_ebb::rule_match::Rule>> {
    let filled = fill_rule_defaults(value);
    velella_ebb::rule_match::Rule::from_value(&filled).map_err(ebb_error)
}

/// Ebb's verdict on whether one rule covers a version. Which rules are candidates stays the detector's choice.
pub fn rule_covers(rule: &Value, version: &str) -> CoreResult<bool> {
    let parsed = parse_rule(rule)?;
    velella_ebb::rule_match::rule_covers(&parsed, version).map_err(ebb_error)
}

/// Whether Ebb judges `rule` to cover any version the semver range admits.
pub fn rule_overlaps(rule: &Value, range: &str) -> CoreResult<bool> {
    let vers = rule.get("vers").and_then(Value::as_str).unwrap_or_default();
    let parsed = velella_ebb::vers::parse_vers_lenient(vers).map_err(ebb_error)?;
    let ranges = vers_ranges(range, &parsed.scheme)?;
    let typed = parse_rule(rule)?;
    for vers_range in ranges {
        let coverage =
            velella_ebb::rule_match::rule_covers_range(&typed, &vers_range).map_err(ebb_error)?;
        if matches!(coverage, "affected" | "partly-affected") {
            return Ok(true);
        }
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn range_overlap_and_ceiling_rules_follow_semver() {
        let rule = json!({"vers": "vers:npm/>=1.0.0"});
        assert!(rule_overlaps(&rule, ">=0.1.0-beta2 || >=1").unwrap());
        assert!(!rule_overlaps(&rule, ">=0.1.0-beta2 <1.0.0").unwrap());
        assert_eq!(
            vers_ranges(">=18.0.0 <20.5.0", "npm").unwrap(),
            vec!["vers:npm/>=18.0.0|<20.5.0"]
        );
        assert_eq!(
            vers_ranges("^20.1.0", "npm").unwrap(),
            vec!["vers:npm/>=20.1.0|<21.0.0-0"]
        );
        assert_eq!(
            vers_ranges("1.2.3 || 2.x", "npm").unwrap(),
            vec!["vers:npm/1.2.3", "vers:npm/>=2.0.0|<3.0.0-0"]
        );
    }
}
