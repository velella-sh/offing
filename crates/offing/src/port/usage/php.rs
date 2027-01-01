//! Port of `src/usage/php.ts`.

use std::collections::{HashMap, HashSet};

use fancy_regex::Regex;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

use crate::port::required::{CoreResult, JsError};
use crate::port::usage::imports::ImportReference;
use crate::port::usage::patterns::escape_pattern;
use crate::port::usage::support::{regex, trim, utf16_index, utf16_len};

pub const PHP_MAX_LINE: usize = 4096;
pub const PHP_MAX_REFERENCE: usize = 200;
const PHP_MAX_ALIASES: usize = 256;
const PHP_MAX_ALIAS_DEPTH: usize = 8;
const PHP_MAX_RECEIVER_FORMS: usize = 64;
pub const PHP_DYNAMIC_ARGUMENT_REASON: &str =
    "the argument is not a string literal, so Offing does not attribute it to a package";
pub const PHP_DYNAMIC_NAME_REASON: &str =
    "the class or function name is a variable, so Offing does not attribute it to a package";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PhpLiteral {
    pub value: String,
    /// UTF-16 end offset of the closing quote (the baseline's `end`).
    pub end: usize,
    pub column: f64,
    pub interpolated: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum PhpArgument {
    Literal { value: String, column: f64 },
    Dynamic,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhpRequire {
    pub line: f64,
    pub keyword_column: f64,
    pub reference: String,
    pub argument: PhpArgument,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PhpScanSkip {
    pub line: f64,
    pub column: f64,
    pub reference: String,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhpAlias {
    pub local: String,
    pub target: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PhpUseHit {
    pub module: String,
    pub line: f64,
    pub column: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PhpUseScan {
    pub imports: Vec<PhpUseHit>,
    pub aliases: Vec<PhpAlias>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PhpCallKind {
    New,
    Static,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhpCallForm {
    pub kind: PhpCallKind,
    pub receiver: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PhpDynamicHit {
    pub line: f64,
    pub column: f64,
    pub reference: String,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PhpRequires {
    pub requires: Vec<PhpRequire>,
    pub skips: Vec<PhpScanSkip>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PhpName {
    pub raw: String,
    pub column: f64,
    pub end: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PhpParsedImport {
    pub module: String,
    pub column: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PhpParsedUse {
    pub imports: Vec<PhpParsedImport>,
    pub aliases: Vec<PhpAlias>,
}

fn units_of(line: &str) -> Vec<u16> {
    line.encode_utf16().collect()
}

fn slice_utf16(text: &str, start: usize, end: usize) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    let start = start.min(units.len());
    let end = end.min(units.len());
    if start >= end {
        return String::new();
    }
    String::from_utf16_lossy(&units[start..end])
}

fn char_at_units(units: &[u16], index: usize) -> Option<char> {
    let unit = *units.get(index)?;
    if (0xd800..=0xdbff).contains(&unit)
        && let Some(low) = units.get(index + 1)
        && (0xdc00..=0xdfff).contains(low)
    {
        return char::decode_utf16([unit, *low]).next().and_then(Result::ok);
    }
    char::from_u32(unit as u32)
}

fn unit_is_space_or_tab(units: &[u16], index: usize) -> bool {
    matches!(units.get(index), Some(unit) if *unit == b' ' as u16 || *unit == b'\t' as u16)
}

fn ident_start_unit(unit: u16) -> bool {
    let byte = unit as u32;
    byte < 128 && ((byte as u8).is_ascii_alphabetic() || byte == b'_' as u32)
}

fn ident_unit(unit: u16) -> bool {
    let byte = unit as u32;
    byte < 128 && ((byte as u8).is_ascii_alphanumeric() || byte == b'_' as u32)
}

fn php_normalize_name_impl(value: &str) -> String {
    value.trim_start_matches('\\').to_owned()
}

/// Single-line quoted PHP string starting at `start` (UTF-16 index).
pub fn read_php_literal(line: &str, start: usize) -> CoreResult<Option<PhpLiteral>> {
    let units = units_of(line);
    let Some(quote) = units.get(start).copied() else {
        return Ok(None);
    };
    let quote = if quote == b'\'' as u16 {
        '\''
    } else if quote == b'"' as u16 {
        '"'
    } else {
        return Ok(None);
    };
    let mut value = String::new();
    let mut escaped = false;
    let mut interpolated = false;
    let mut index = start + 1;
    while index < units.len() {
        let character = char_at_units(&units, index);
        if escaped {
            if let Some(character) = character {
                value.push(character);
            }
            escaped = false;
            index += 1;
            continue;
        }
        if character == Some('\\') {
            escaped = true;
            index += 1;
            continue;
        }
        if character == Some(quote) {
            return Ok(Some(PhpLiteral {
                value,
                end: index + 1,
                column: (start + 2) as f64,
                interpolated,
            }));
        }
        if quote == '"' && character == Some('$') {
            interpolated = true;
        }
        if let Some(character) = character {
            value.push(character);
        }
        index += 1;
    }
    Ok(None)
}

pub fn php_normalize_name(value: &str) -> String {
    php_normalize_name_impl(value)
}

pub fn php_last_segment(name: &str) -> String {
    let normalized = php_normalize_name_impl(name);
    match normalized.rfind('\\') {
        None => normalized,
        Some(slash) => normalized[slash + 1..].to_owned(),
    }
}

fn read_php_name_units(units: &[u16], cursor: usize) -> Option<PhpName> {
    let mut offset = 0usize;
    if units.get(cursor) == Some(&(b'\\' as u16)) {
        offset = 1;
    }
    let start = cursor + offset;
    if !units.get(start).is_some_and(|unit| ident_start_unit(*unit)) {
        return None;
    }
    let mut end = start + 1;
    while end < units.len() && ident_unit(units[end]) {
        end += 1;
    }
    loop {
        if units.get(end) != Some(&(b'\\' as u16)) {
            break;
        }
        let Some(next) = units.get(end + 1) else {
            break;
        };
        if !ident_start_unit(*next) {
            break;
        }
        end += 2;
        while end < units.len() && ident_unit(units[end]) {
            end += 1;
        }
    }
    let raw = String::from_utf16_lossy(&units[cursor..end]);
    Some(PhpName {
        raw,
        column: (cursor + offset + 1) as f64,
        end,
    })
}

pub fn read_php_name(line: &str, cursor: usize) -> Option<PhpName> {
    read_php_name_units(&units_of(line), cursor)
}

fn php_word_at_units(units: &[u16], cursor: usize, word: &str) -> bool {
    let word_units: Vec<u16> = word.encode_utf16().collect();
    let Some(slice) = units.get(cursor..cursor + word_units.len()) else {
        return false;
    };
    if slice != word_units.as_slice() {
        return false;
    }
    let after = units.get(cursor + word_units.len()).copied();
    match after {
        None => true,
        Some(unit) => {
            let byte = unit as u32;
            let is_word = byte < 128 && {
                let value = byte as u8;
                value.is_ascii_alphanumeric() || value == b'_'
            };
            !(is_word || byte == '$' as u32)
        }
    }
}

pub fn php_word_at(line: &str, cursor: usize, word: &str) -> bool {
    php_word_at_units(&units_of(line), cursor, word)
}

fn read_php_alias_units(units: &[u16], cursor: usize) -> Option<(String, usize)> {
    if !units
        .get(cursor)
        .is_some_and(|unit| ident_start_unit(*unit))
    {
        return None;
    }
    let mut end = cursor + 1;
    while end < units.len() && ident_unit(units[end]) {
        end += 1;
    }
    Some((String::from_utf16_lossy(&units[cursor..end]), end))
}

fn read_php_group_units(units: &[u16], prefix: &str, brace: usize) -> Option<PhpParsedUse> {
    let mut imports = Vec::new();
    let mut aliases = Vec::new();
    let mut cursor = brace + 1;
    while cursor < units.len() {
        while cursor < units.len()
            && matches!(
                units[cursor],
                unit if unit == b' ' as u16 || unit == b'\t' as u16 || unit == b',' as u16
            )
        {
            cursor += 1;
        }
        if units.get(cursor) == Some(&(b'}' as u16)) {
            return (!imports.is_empty()).then_some(PhpParsedUse { imports, aliases });
        }
        let name = read_php_name_units(units, cursor)?;
        if name.raw.contains('\\') {
            return None;
        }
        cursor = name.end;
        while unit_is_space_or_tab(units, cursor) {
            cursor += 1;
        }
        let mut local = name.raw.clone();
        if php_word_at_units(units, cursor, "as") {
            cursor += 2;
            while unit_is_space_or_tab(units, cursor) {
                cursor += 1;
            }
            let (alias, end) = read_php_alias_units(units, cursor)?;
            local = alias;
            cursor = end;
        }
        let module = format!("{prefix}\\{}", name.raw);
        imports.push(PhpParsedImport {
            module: module.clone(),
            column: name.column,
        });
        aliases.push(PhpAlias {
            local,
            target: module,
        });
    }
    None
}

pub fn read_php_group(line: &str, prefix: &str, brace: usize) -> Option<PhpParsedUse> {
    read_php_group_units(&units_of(line), prefix, brace)
}

fn read_php_use_units(units: &[u16], start: usize) -> Option<PhpParsedUse> {
    let mut cursor = start + "use".len();
    let skip_space = |cursor: &mut usize| {
        while unit_is_space_or_tab(units, *cursor) {
            *cursor += 1;
        }
    };
    skip_space(&mut cursor);
    if units.get(cursor) == Some(&(b'(' as u16)) {
        return None;
    }
    if php_word_at_units(units, cursor, "function") {
        cursor += "function".len();
        skip_space(&mut cursor);
    } else if php_word_at_units(units, cursor, "const") {
        cursor += "const".len();
        skip_space(&mut cursor);
    }
    let name = read_php_name_units(units, cursor)?;
    cursor = name.end;
    skip_space(&mut cursor);
    if units.get(cursor) == Some(&(b'\\' as u16)) {
        let mut look = cursor + 1;
        while unit_is_space_or_tab(units, look) {
            look += 1;
        }
        if units.get(look) == Some(&(b'{' as u16)) {
            cursor = look;
        }
    }
    if units.get(cursor) == Some(&(b'{' as u16)) {
        return read_php_group_units(units, &php_normalize_name(&name.raw), cursor);
    }
    let mut local = php_last_segment(&name.raw);
    if php_word_at_units(units, cursor, "as") {
        cursor += 2;
        skip_space(&mut cursor);
        let (alias, _) = read_php_alias_units(units, cursor)?;
        local = alias;
    }
    let module = php_normalize_name(&name.raw);
    if module.is_empty() || local.is_empty() {
        return None;
    }
    Some(PhpParsedUse {
        imports: vec![PhpParsedImport {
            module: module.clone(),
            column: name.column,
        }],
        aliases: vec![PhpAlias {
            local,
            target: module,
        }],
    })
}

pub fn read_php_use(line: &str, start: usize) -> Option<PhpParsedUse> {
    read_php_use_units(&units_of(line), start)
}

pub fn resolve_php_alias(
    name: &str,
    assigned: &IndexMap<String, String>,
    memo: &mut HashMap<String, Option<String>>,
) -> Option<String> {
    if let Some(cached) = memo.get(name) {
        return cached.clone();
    }
    let mut current = name.to_owned();
    let mut seen: HashSet<String> = HashSet::new();
    for _ in 0..PHP_MAX_ALIAS_DEPTH {
        if seen.contains(&current) {
            memo.insert(name.to_owned(), None);
            return None;
        }
        seen.insert(current.clone());
        if let Some(exact) = assigned.get(&current)
            && !exact.is_empty()
        {
            current = exact.clone();
            continue;
        }
        let Some(slash) = current.find('\\') else {
            memo.insert(name.to_owned(), Some(current.clone()));
            return Some(current);
        };
        let head = &current[..slash];
        match assigned.get(head) {
            Some(head_target) if !head_target.is_empty() => {
                current = format!("{head_target}{}", &current[slash..]);
            }
            _ => {
                memo.insert(name.to_owned(), Some(current.clone()));
                return Some(current);
            }
        }
    }
    memo.insert(name.to_owned(), None);
    None
}

pub fn php_uses(lines: &[String], masked_lines: &[String]) -> CoreResult<PhpUseScan> {
    let keyword = regex(r"(?<![A-Za-z0-9_$>-])use(?![A-Za-z0-9_])")?;
    let mut assigned: IndexMap<String, String> = IndexMap::new();
    let mut imports: Vec<PhpUseHit> = Vec::new();
    for (index, masked) in masked_lines.iter().enumerate() {
        let line = lines.get(index).cloned().unwrap_or_default();
        if utf16_len(&line) > PHP_MAX_LINE || utf16_len(masked) > PHP_MAX_LINE {
            continue;
        }
        for matched in keyword.find_iter(masked) {
            let matched = matched
                .map_err(|error| JsError::syntax_error(format!("invalid regex: {error}")))?;
            if assigned.len() >= PHP_MAX_ALIASES {
                continue;
            }
            let match_index = utf16_index(masked, matched.start());
            let Some(parsed) = read_php_use(&line, match_index) else {
                continue;
            };
            for hit in parsed.imports {
                imports.push(PhpUseHit {
                    module: hit.module,
                    line: (index + 1) as f64,
                    column: hit.column,
                });
            }
            for alias in parsed.aliases {
                if assigned.len() >= PHP_MAX_ALIASES {
                    break;
                }
                assigned.insert(alias.local, alias.target);
            }
        }
    }
    let mut memo: HashMap<String, Option<String>> = HashMap::new();
    let mut aliases = Vec::new();
    let keys: Vec<String> = assigned.keys().cloned().collect();
    for local in keys {
        let target = resolve_php_alias(&local, &assigned, &mut memo);
        if let Some(target) = target
            && target != local
        {
            aliases.push(PhpAlias { local, target });
        }
    }
    Ok(PhpUseScan { imports, aliases })
}

fn valid_php_class_name(value: &str) -> bool {
    if value.is_empty() {
        return false;
    }
    let mut segments = value.split('\\');
    let Some(first) = segments.next() else {
        return false;
    };
    if !valid_php_identifier(first) {
        return false;
    }
    segments.all(valid_php_identifier)
}

fn valid_php_identifier(value: &str) -> bool {
    let mut characters = value.chars();
    let Some(first) = characters.next() else {
        return false;
    };
    (first.is_ascii_alphabetic() || first == '_')
        && characters.all(|character| character.is_ascii_alphanumeric() || character == '_')
}

pub fn php_call_forms(target: &str, aliases: &[PhpAlias]) -> Vec<PhpCallForm> {
    let kind: PhpCallKind;
    let class_name: String;
    let method: Option<String>;
    if let Some(rest) = target.strip_prefix("new ") {
        kind = PhpCallKind::New;
        class_name = php_normalize_name(trim(rest));
        if !valid_php_class_name(&class_name) {
            return Vec::new();
        }
        method = None;
    } else {
        let Some(split) = target.rfind("::") else {
            return Vec::new();
        };
        if split == 0 {
            return Vec::new();
        }
        kind = PhpCallKind::Static;
        class_name = php_normalize_name(&target[..split]);
        let method_name = &target[split + 2..];
        if !valid_php_class_name(&class_name) || !valid_php_identifier(method_name) {
            return Vec::new();
        }
        method = Some(method_name.to_owned());
    }
    let form_for = |receiver: String| PhpCallForm {
        kind,
        receiver,
        method: method.clone(),
    };
    let mut forms = vec![form_for(class_name.clone())];
    let kind_key = match kind {
        PhpCallKind::New => "new",
        PhpCallKind::Static => "static",
    };
    let method_key = method.as_deref().unwrap_or("");
    let mut seen: HashSet<String> = HashSet::new();
    seen.insert(format!("{kind_key}\0{class_name}\0{method_key}"));
    for alias in aliases {
        if forms.len() >= PHP_MAX_RECEIVER_FORMS {
            break;
        }
        let receiver = if alias.target == class_name {
            Some(alias.local.clone())
        } else if class_name.starts_with(&format!("{}\\", alias.target)) {
            Some(format!(
                "{}{}",
                alias.local,
                &class_name[alias.target.len()..]
            ))
        } else {
            None
        };
        let Some(receiver) = receiver else {
            continue;
        };
        if !valid_php_class_name(&receiver) {
            continue;
        }
        let key = format!("{kind_key}\0{receiver}\0{method_key}");
        if seen.contains(&key) {
            continue;
        }
        seen.insert(key);
        forms.push(form_for(receiver));
    }
    forms
}

pub fn php_call_pattern(forms: &[PhpCallForm]) -> CoreResult<Regex> {
    let mut ordered: Vec<&PhpCallForm> = forms.iter().collect();
    ordered.sort_by_key(|left| std::cmp::Reverse(utf16_len(&left.receiver)));
    let parts: Vec<String> = ordered
        .iter()
        .map(|form| {
            let receiver = form
                .receiver
                .split('\\')
                .map(escape_pattern)
                .collect::<Vec<_>>()
                .join("\\\\");
            if form.kind == PhpCallKind::New {
                format!("new\\s+\\\\?{receiver}(?![A-Za-z0-9_\\\\:])")
            } else {
                format!(
                    "\\\\?{receiver}\\s*::\\s*{}\\s*\\(",
                    escape_pattern(form.method.as_deref().unwrap_or(""))
                )
            }
        })
        .collect();
    let pattern = format!("(?<![A-Za-z0-9_$\\\\])(?:{})", parts.join("|"));
    regex(&pattern)
}

pub fn php_variable_calls(
    lines: &[String],
    masked_lines: &[String],
) -> CoreResult<Vec<PhpDynamicHit>> {
    let variable_new = regex(r"(?<![A-Za-z0-9_$\\])new\s+\$[A-Za-z_][A-Za-z0-9_]*")?;
    let variable_static =
        regex(r"(?<![A-Za-z0-9_$\\])\$[A-Za-z_][A-Za-z0-9_]*\s*::\s*[A-Za-z_][A-Za-z0-9_]*\s*\(")?;
    let long_line_hint = regex(r"new\s+\$|\$[A-Za-z_][A-Za-z0-9_]*\s*::")?;
    let mut found = Vec::new();
    for (index, masked) in masked_lines.iter().enumerate() {
        let line = lines.get(index).cloned().unwrap_or_default();
        if utf16_len(&line) > PHP_MAX_LINE || utf16_len(masked) > PHP_MAX_LINE {
            if long_line_hint.is_match(masked).unwrap_or(false) {
                found.push(PhpDynamicHit {
                    line: (index + 1) as f64,
                    column: 1.0,
                    reference: trim(&slice_utf16(&line, 0, PHP_MAX_REFERENCE)).to_owned(),
                    reason: format!("line longer than {PHP_MAX_LINE} characters"),
                });
            }
            continue;
        }
        for pattern in [&variable_new, &variable_static] {
            for matched in pattern.find_iter(masked) {
                let matched = matched
                    .map_err(|error| JsError::syntax_error(format!("invalid regex: {error}")))?;
                let match_index = utf16_index(masked, matched.start());
                let match_units = utf16_len(matched.as_str());
                found.push(PhpDynamicHit {
                    line: (index + 1) as f64,
                    column: (match_index + 1) as f64,
                    reference: trim(&slice_utf16(&line, match_index, match_index + match_units))
                        .to_owned(),
                    reason: PHP_DYNAMIC_NAME_REASON.to_owned(),
                });
            }
        }
    }
    Ok(found)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PhpRequireAt {
    pub keyword_column: f64,
    pub reference: String,
    pub argument: PhpArgument,
}

pub fn php_require_at(line: &str, match_index: usize, keyword_length: usize) -> PhpRequireAt {
    let reference = trim(&slice_utf16(
        line,
        match_index,
        match_index + PHP_MAX_REFERENCE,
    ))
    .to_owned();
    let units = units_of(line);
    let mut cursor = match_index + keyword_length;
    while unit_is_space_or_tab(&units, cursor) {
        cursor += 1;
    }
    if units.get(cursor) == Some(&(b'(' as u16)) {
        cursor += 1;
        while unit_is_space_or_tab(&units, cursor) {
            cursor += 1;
        }
    }
    let literal = read_php_literal(line, cursor).ok().flatten();
    let mut after = literal
        .as_ref()
        .map(|literal| literal.end)
        .unwrap_or(cursor);
    while unit_is_space_or_tab(&units, after) {
        after += 1;
    }
    let transformed = literal
        .as_ref()
        .is_some_and(|literal| literal.interpolated || units.get(after) == Some(&(b'.' as u16)));
    let argument = match literal {
        Some(literal) if !transformed => PhpArgument::Literal {
            value: literal.value,
            column: literal.column,
        },
        _ => PhpArgument::Dynamic,
    };
    PhpRequireAt {
        keyword_column: (match_index + 1) as f64,
        reference,
        argument,
    }
}

pub fn php_requires(lines: &[String], masked_lines: &[String]) -> CoreResult<PhpRequires> {
    let keyword =
        regex(r"(?<![A-Za-z0-9_$>-])(require_once|include_once|require|include)(?![A-Za-z0-9_])")?;
    let mut requires = Vec::new();
    let mut skips = Vec::new();
    for (index, masked) in masked_lines.iter().enumerate() {
        let line = lines.get(index).cloned().unwrap_or_default();
        if utf16_len(&line) > PHP_MAX_LINE || utf16_len(masked) > PHP_MAX_LINE {
            if masked.contains("require") || masked.contains("include") {
                skips.push(PhpScanSkip {
                    line: (index + 1) as f64,
                    column: 1.0,
                    reference: trim(&slice_utf16(&line, 0, PHP_MAX_REFERENCE)).to_owned(),
                    reason: format!("line longer than {PHP_MAX_LINE} characters"),
                });
            }
            continue;
        }
        for captured in keyword.captures_iter(masked) {
            let captured = captured
                .map_err(|error| JsError::syntax_error(format!("invalid regex: {error}")))?;
            let Some(whole) = captured.get(0) else {
                continue;
            };
            let Some(keyword_match) = captured.get(1) else {
                continue;
            };
            let match_index = utf16_index(masked, whole.start());
            let keyword_length = utf16_len(keyword_match.as_str());
            let parsed = php_require_at(&line, match_index, keyword_length);
            requires.push(PhpRequire {
                line: (index + 1) as f64,
                keyword_column: parsed.keyword_column,
                reference: parsed.reference,
                argument: parsed.argument,
            });
        }
    }
    Ok(PhpRequires { requires, skips })
}

pub fn php_imports_from_requires(
    lines: &[String],
    masked_lines: &[String],
) -> CoreResult<Vec<ImportReference>> {
    let mut references = Vec::new();
    for invocation in php_requires(lines, masked_lines)?.requires {
        let PhpArgument::Literal { value, column } = invocation.argument else {
            continue;
        };
        let module = value.strip_suffix(".php").unwrap_or(&value);
        if module.is_empty() {
            continue;
        }
        references.push(ImportReference {
            module: module.to_owned(),
            line: invocation.line,
            column,
            bindings: Vec::new(),
        });
    }
    Ok(references)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| (*item).to_owned()).collect()
    }

    #[test]
    fn reads_literals_and_uses_matching_the_baseline() {
        let literal = read_php_literal("x = 'a\\'b'", 4).unwrap().unwrap();
        assert_eq!(literal.value, "a'b");
        assert_eq!(literal.end, 10);
        assert_eq!(literal.column, 6.0);
        assert!(!literal.interpolated);
        let interpolated = read_php_literal("x = \"a$b\"", 4).unwrap().unwrap();
        assert_eq!(interpolated.value, "a$b");
        assert_eq!(interpolated.end, 9);
        assert!(interpolated.interpolated);

        let source = lines(&[
            "use Foo\\Bar;",
            "use function Foo\\baz;",
            "use const FOO;",
            "use Foo\\{A, B as C};",
            "use Foo\\Bar as Baz;",
        ]);
        let scan = php_uses(&source, &source).unwrap();
        assert_eq!(scan.imports.len(), 6);
        assert_eq!(scan.imports[0].module, "Foo\\Bar");
        assert_eq!(scan.imports[0].column, 5.0);
        assert_eq!(scan.imports[4].module, "Foo\\B");
        assert_eq!(scan.imports[4].column, 13.0);
        let alias_pairs: Vec<(&str, &str)> = scan
            .aliases
            .iter()
            .map(|alias| (alias.local.as_str(), alias.target.as_str()))
            .collect();
        assert_eq!(
            alias_pairs,
            vec![
                ("Bar", "Foo\\Bar"),
                ("baz", "Foo\\baz"),
                ("A", "Foo\\A"),
                ("C", "Foo\\B"),
                ("Baz", "Foo\\Bar"),
            ]
        );
    }

    #[test]
    fn serializes_arguments_and_call_forms_like_the_baseline() {
        let literal = serde_json::to_value(PhpArgument::Literal {
            value: "x".to_owned(),
            column: 3.0,
        })
        .unwrap();
        assert_eq!(literal["kind"], "literal");
        assert_eq!(literal["value"], "x");
        assert_eq!(literal["column"], 3.0);
        let dynamic = serde_json::to_value(PhpArgument::Dynamic).unwrap();
        assert_eq!(dynamic, serde_json::json!({"kind": "dynamic"}));
        let form = serde_json::to_value(PhpCallForm {
            kind: PhpCallKind::New,
            receiver: "Foo".to_owned(),
            method: None,
        })
        .unwrap();
        assert_eq!(form, serde_json::json!({"kind": "new", "receiver": "Foo"}));
        let require = serde_json::to_value(PhpRequire {
            line: 1.0,
            keyword_column: 2.0,
            reference: "require 'x'".to_owned(),
            argument: PhpArgument::Dynamic,
        })
        .unwrap();
        assert_eq!(require["keywordColumn"], 2.0);
        assert!(require.get("keyword_column").is_none());
    }

    #[test]
    fn reads_requires_calls_and_call_patterns() {
        let source = lines(&[
            "require 'lib/a.php';",
            "require_once(\"x/b.php\");",
            "include $path;",
            "include \"a\" . \"b\";",
            "$cls::create();",
        ]);
        let scan = php_requires(&source, &source).unwrap();
        assert_eq!(scan.requires.len(), 4);
        assert_eq!(scan.requires[0].keyword_column, 1.0);
        assert_eq!(
            scan.requires[0].argument,
            PhpArgument::Literal {
                value: "lib/a.php".to_owned(),
                column: 10.0
            }
        );
        assert_eq!(
            scan.requires[1].argument,
            PhpArgument::Literal {
                value: "x/b.php".to_owned(),
                column: 15.0
            }
        );
        assert_eq!(scan.requires[2].argument, PhpArgument::Dynamic);
        assert_eq!(scan.requires[3].argument, PhpArgument::Dynamic);
        let imports = php_imports_from_requires(&source, &source).unwrap();
        assert_eq!(imports.len(), 2);
        assert_eq!(imports[0].module, "lib/a");
        assert_eq!(imports[1].column, 15.0);

        let hits = php_variable_calls(&source, &source).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].column, 1.0);
        assert_eq!(hits[0].reference, "$cls::create(");

        let aliases = vec![
            PhpAlias {
                local: "Bar".to_owned(),
                target: "Foo\\Bar".to_owned(),
            },
            PhpAlias {
                local: "Baz".to_owned(),
                target: "Foo\\Bar".to_owned(),
            },
        ];
        let forms = php_call_forms("new Foo\\Bar", &aliases);
        assert_eq!(
            forms
                .iter()
                .map(|form| form.receiver.as_str())
                .collect::<Vec<_>>(),
            vec!["Foo\\Bar", "Bar", "Baz"]
        );
        let forms = php_call_forms("Foo\\Bar::make", &aliases);
        assert_eq!(forms[0].kind, PhpCallKind::Static);
        assert_eq!(forms[0].method.as_deref(), Some("make"));
        let pattern = php_call_pattern(&forms).unwrap();
        assert!(pattern.is_match("Foo\\Bar::make()").unwrap());
        assert!(pattern.is_match("\\Bar::make ()").unwrap());
        assert!(!pattern.is_match("xBar::make()").unwrap());
        let new_pattern = php_call_pattern(&php_call_forms("new Foo\\Bar", &aliases)).unwrap();
        assert!(new_pattern.is_match("new \\Foo\\Bar()").unwrap());
        assert!(!new_pattern.is_match("new Foo\\Barista()").unwrap());
    }
}
