//! Port of `src/detectors/npm/lockfiles/pnpm-lock.ts` with a package-local YAML subset reader.

use crate::port::detectors::npm::lockfiles::shared::{
    LockData, add_edges, add_resolved, js_object_entries,
};
use crate::port::detectors::npm::semver_shim;
use serde_json::{Map, Value};
use std::collections::HashMap;

fn package_from_pnpm_key(raw_key: &str) -> Option<(String, String)> {
    let key = raw_key.strip_prefix('/').unwrap_or(raw_key);
    let key = match (key.find('('), key.ends_with(')')) {
        (Some(index), true) if index + 2 < key.len() => &key[..index],
        _ => key,
    };
    let separator = key.rfind('@')?;
    if separator == 0 {
        return None;
    }
    let name = key[..separator].to_owned();
    let version = key[separator + 1..].to_owned();
    semver_shim::valid(&version)?;
    Some((name, version))
}

fn quote_starts(chars: &[char], index: usize) -> bool {
    let mut previous = index;
    while previous > 0 && chars[previous - 1].is_whitespace() {
        previous -= 1;
    }
    if previous == 0 {
        return true;
    }
    match chars[previous - 1] {
        ':' | '[' | '{' | ',' | '?' => true,
        '-' => chars[..previous - 1]
            .iter()
            .all(|character| character.is_whitespace()),
        _ => false,
    }
}

fn strip_comment(text: &str, quote: &mut Option<char>) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut index = 0;
    while index < chars.len() {
        let character = chars[index];
        if let Some(active) = *quote {
            out.push(character);
            if (active == '\'' && character == '\'' && chars.get(index + 1) == Some(&'\''))
                || (active == '"' && character == '\\' && index + 1 < chars.len())
            {
                index += 1;
                out.push(chars[index]);
            } else if character == active {
                *quote = None;
            }
        } else if (character == '\'' || character == '"') && quote_starts(&chars, index) {
            *quote = Some(character);
            out.push(character);
        } else if character == '#' && (index == 0 || chars[index - 1].is_whitespace()) {
            break;
        } else {
            out.push(character);
        }
        index += 1;
    }
    out
}

#[derive(Clone, Copy, Default)]
struct FlowState {
    depth: i32,
    quote: Option<char>,
    plain: bool,
}

impl FlowState {
    fn is_open(self) -> bool {
        self.depth > 0 || self.quote.is_some()
    }
}

fn scan_flow(text: &str, mut state: FlowState) -> Option<FlowState> {
    let chars: Vec<char> = text.chars().collect();
    let mut index = 0;
    while index < chars.len() {
        let character = chars[index];
        if let Some(active) = state.quote {
            if (active == '\'' && character == '\'' && chars.get(index + 1) == Some(&'\''))
                || (active == '"' && character == '\\' && index + 1 < chars.len())
            {
                index += 1;
            } else if character == active {
                state.quote = None;
                if state.depth == 0 {
                    state.plain = true;
                }
            }
            index += 1;
            continue;
        }
        if state.depth > 0 {
            match character {
                '\'' | '"' if quote_starts(&chars, index) => state.quote = Some(character),
                '[' | '{' => state.depth += 1,
                ']' | '}' => {
                    state.depth -= 1;
                    if state.depth < 0 {
                        return None;
                    }
                    if state.depth == 0 {
                        state.plain = true;
                    }
                }
                _ => {}
            }
            index += 1;
            continue;
        }
        if character == '\'' || character == '"' {
            if quote_starts(&chars, index) {
                state.quote = Some(character);
                state.plain = false;
            } else {
                state.plain = true;
            }
        } else if character == '-'
            && !state.plain
            && (index == 0 || chars[index - 1].is_whitespace())
            && (index + 1 == chars.len() || chars[index + 1].is_whitespace())
        {
            // Sequence indicator: the following token starts a new node.
        } else if character == ':' && (index + 1 == chars.len() || chars[index + 1].is_whitespace())
        {
            state.plain = false;
        } else if character.is_whitespace() {
            // Whitespace separates tokens without starting a plain scalar.
        } else if matches!(character, ']' | '}') && !state.plain {
            return None;
        } else if matches!(character, '[' | '{') && !state.plain {
            state.depth = 1;
        } else {
            state.plain = true;
        }
        index += 1;
    }
    Some(state)
}

struct Line {
    indent: usize,
    text: String,
}

fn document_marker(line: &str) -> bool {
    if line.starts_with([' ', '\t']) {
        return false;
    }
    for marker in ["---", "..."] {
        if let Some(rest) = line.strip_prefix(marker) {
            if rest.is_empty() {
                return true;
            }
            if rest.starts_with([' ', '\t']) {
                let trimmed = rest.trim_start_matches([' ', '\t']);
                if trimmed.is_empty() || trimmed.starts_with('#') {
                    return true;
                }
            }
        }
    }
    false
}

fn split_documents(contents: &str) -> Vec<String> {
    let contents = contents.strip_prefix('\u{feff}').unwrap_or(contents);
    let mut documents: Vec<Vec<&str>> = vec![Vec::new()];
    for line in contents.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if document_marker(line) {
            documents.push(Vec::new());
        } else if let Some(last) = documents.last_mut() {
            last.push(line);
        }
    }
    documents
        .into_iter()
        .map(|lines| lines.join("\n"))
        .filter(|document| !document.trim().is_empty())
        .collect()
}

fn marker_at_end(text: &str) -> Result<Option<(usize, String)>, ()> {
    let indexed: Vec<(usize, char)> = text.char_indices().collect();
    let chars: Vec<char> = indexed.iter().map(|(_, character)| *character).collect();
    let mut quote: Option<char> = None;
    let mut index = 0;
    let mut token_start: Option<usize> = None;
    while index < chars.len() {
        let character = chars[index];
        let byte_index = indexed[index].0;
        if let Some(active) = quote {
            if (active == '\'' && character == '\'' && chars.get(index + 1) == Some(&'\''))
                || (active == '"' && character == '\\' && index + 1 < chars.len())
            {
                index += 1;
            } else if character == active {
                quote = None;
            }
            token_start = None;
        } else if (character == '\'' || character == '"') && quote_starts(&chars, index) {
            quote = Some(character);
            token_start = None;
        } else if character.is_whitespace() {
            token_start = None;
        } else if token_start.is_none() {
            token_start = Some(byte_index);
        }
        index += 1;
    }
    let Some(start) = token_start else {
        return Ok(None);
    };
    if start == 0 {
        return Ok(None);
    }
    let prefix = &text[..start];
    let trimmed_prefix = prefix.trim_end();
    if !(trimmed_prefix.ends_with(':') || trimmed_prefix == "-") {
        return Ok(None);
    }
    let token = &text[start..];
    if !(token.starts_with('|') || token.starts_with('>')) {
        return Ok(None);
    }
    let rest: Vec<char> = token[1..].chars().collect();
    let valid = match rest.as_slice() {
        [] => true,
        ['+' | '-'] => true,
        [digit] => ('1'..='9').contains(digit),
        ['+' | '-', digit] => ('1'..='9').contains(digit),
        [digit, '+' | '-'] => ('1'..='9').contains(digit),
        _ => false,
    };
    if !valid {
        return Err(());
    }
    Ok(Some((start, token.to_owned())))
}

fn quote_yaml_scalar(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

fn block_value(marker: &str, header_indent: usize, raw_lines: &[&str]) -> Option<String> {
    let folded = marker.starts_with('>');
    let strip = marker.contains('-');
    let keep = marker.contains('+');
    let explicit_indent = marker
        .chars()
        .find(|character| ('1'..='9').contains(character))
        .and_then(|character| character.to_digit(10))
        .map(|digits| digits as usize);
    let base_indent = match explicit_indent {
        Some(digits) => header_indent + digits,
        None => raw_lines
            .iter()
            .find(|line| !line.trim().is_empty())
            .map(|line| {
                line.chars()
                    .take_while(|character| *character == ' ')
                    .count()
            })
            .unwrap_or(header_indent + 1),
    };
    let mut content: Vec<(String, bool)> = Vec::new();
    for line in raw_lines {
        if line.trim().is_empty() {
            content.push((String::new(), false));
            continue;
        }
        let leading = line
            .chars()
            .take_while(|character| *character == ' ')
            .count();
        if leading < base_indent {
            return None;
        }
        let stripped: String = line.chars().skip(base_indent).collect();
        let more_indented = stripped.starts_with([' ', '\t']);
        content.push((stripped, more_indented));
    }
    let trailing_blank = content
        .iter()
        .rev()
        .take_while(|(line, _)| line.is_empty())
        .count();
    let core_len = content.len() - trailing_blank;
    let core = &content[..core_len];
    let mut value = if folded {
        let mut folded_text = String::new();
        let mut index = 0;
        let mut previous_more: Option<bool> = None;
        let mut blanks = 0usize;
        while index < core.len() {
            let (line, more_indented) = &core[index];
            if line.is_empty() {
                if previous_more.is_none() {
                    folded_text.push('\n');
                } else {
                    blanks += 1;
                }
                index += 1;
                continue;
            }
            if let Some(previous) = previous_more {
                if blanks > 0 {
                    let count = if previous || *more_indented {
                        blanks + 1
                    } else {
                        blanks
                    };
                    for _ in 0..count {
                        folded_text.push('\n');
                    }
                } else if previous || *more_indented {
                    folded_text.push('\n');
                } else {
                    folded_text.push(' ');
                }
            }
            folded_text.push_str(line);
            previous_more = Some(*more_indented);
            blanks = 0;
            index += 1;
        }
        folded_text
    } else {
        core.iter()
            .map(|(line, _)| line.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    };
    if core_len > 0 && !strip {
        value.push('\n');
    }
    if keep {
        for _ in 0..trailing_blank {
            value.push('\n');
        }
    }
    Some(value)
}

fn preprocess(contents: &str) -> Option<Vec<Line>> {
    let raw_lines: Vec<&str> = contents
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect();
    let mut lines = Vec::new();
    let mut quote_state: Option<char> = None;
    let mut index = 0;
    while index < raw_lines.len() {
        let raw = raw_lines[index];
        let leading: String = raw
            .chars()
            .take_while(|character| *character == ' ' || *character == '\t')
            .collect();
        if leading.contains('\t') {
            return None;
        }
        let indent = leading.len();
        let carried_quote = quote_state.is_some();
        let text = strip_comment(raw, &mut quote_state).trim().to_owned();
        if text.is_empty() {
            if quote_state.is_some() || carried_quote {
                lines.push(Line {
                    indent,
                    text: String::new(),
                });
            }
            index += 1;
            continue;
        }
        if !carried_quote && let Some((marker_start, marker)) = marker_at_end(&text).ok()? {
            let header = text.clone();
            let mut block_lines = Vec::new();
            let mut next = index + 1;
            while next < raw_lines.len() {
                let candidate = raw_lines[next];
                if candidate.trim().is_empty() {
                    block_lines.push(candidate);
                    next += 1;
                    continue;
                }
                let spaces = candidate
                    .chars()
                    .take_while(|character| *character == ' ')
                    .count();
                if spaces > indent {
                    block_lines.push(candidate);
                    next += 1;
                } else {
                    break;
                }
            }
            let value = block_value(&marker, indent, &block_lines)?;
            let prefix = &header[..marker_start];
            lines.push(Line {
                indent,
                text: format!("{prefix}{}", quote_yaml_scalar(&value)),
            });
            index = next;
            continue;
        }
        lines.push(Line { indent, text });
        index += 1;
    }
    let mut merged: Vec<Line> = Vec::new();
    let mut pending: Option<Line> = None;
    let mut flow = FlowState::default();
    for line in lines {
        if let Some(current) = pending.as_mut() {
            let trailing_backslash = current
                .text
                .chars()
                .rev()
                .take_while(|character| *character == '\\')
                .count()
                % 2
                == 1;
            if flow.quote == Some('"') && trailing_backslash {
                current.text.pop();
                current.text.push_str(&line.text);
                flow = scan_flow(&line.text, flow)?;
            } else if line.text.is_empty() {
                current.text.push('\n');
            } else {
                if !current.text.ends_with('\n') {
                    current.text.push(' ');
                }
                current.text.push_str(&line.text);
                flow = scan_flow(&line.text, flow)?;
            }
            if !flow.is_open() {
                merged.push(pending.take()?);
            }
        } else {
            let state = scan_flow(&line.text, FlowState::default())?;
            if !state.is_open() {
                merged.push(line);
            } else {
                flow = state;
                pending = Some(line);
            }
        }
    }
    if pending.is_some() {
        return None;
    }
    Some(merged)
}

fn split_key(text: &str) -> Option<(String, String)> {
    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() {
        return None;
    }
    if chars[0] == '\'' || chars[0] == '"' {
        let quote = chars[0];
        let mut key = String::new();
        let mut index = 1;
        while index < chars.len() {
            if chars[index] == quote {
                if quote == '\'' && chars.get(index + 1) == Some(&'\'') {
                    key.push('\'');
                    index += 2;
                    continue;
                }
                index += 1;
                break;
            }
            if quote == '"' && chars[index] == '\\' && index + 1 < chars.len() {
                index += 1;
                key.push(chars[index]);
            } else {
                key.push(chars[index]);
            }
            index += 1;
        }
        while index < chars.len() && chars[index].is_whitespace() {
            index += 1;
        }
        if chars.get(index) != Some(&':') {
            return None;
        }
        index += 1;
        let rest: String = chars[index..].iter().collect();
        return Some((key, rest.trim().to_owned()));
    }
    let mut index = 0;
    while index < chars.len() {
        if chars[index] == ':' && (index + 1 == chars.len() || chars[index + 1].is_whitespace()) {
            let key: String = chars[..index].iter().collect();
            let rest: String = chars[index + 1..].iter().collect();
            return Some((key.trim().to_owned(), rest.trim().to_owned()));
        }
        index += 1;
    }
    None
}

struct Flow<'a> {
    chars: Vec<char>,
    position: usize,
    anchors: &'a mut HashMap<String, Value>,
}

impl<'a> Flow<'a> {
    fn new(text: &str, anchors: &'a mut HashMap<String, Value>) -> Self {
        Self {
            chars: text.chars().collect(),
            position: 0,
            anchors,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.position).copied()
    }

    fn skip(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.position += 1;
        }
    }

    fn parse_quoted(&mut self, quote: char) -> Option<Value> {
        self.position += 1;
        let mut value = String::new();
        while let Some(character) = self.peek() {
            self.position += 1;
            if character == quote {
                if quote == '\'' && self.peek() == Some('\'') {
                    value.push('\'');
                    self.position += 1;
                    continue;
                }
                return Some(Value::String(value));
            }
            if quote == '"' && character == '\\' {
                let next = self.peek()?;
                self.position += 1;
                value.push(match next {
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    other => other,
                });
            } else {
                value.push(character);
            }
        }
        None
    }

    fn anchor_name(&mut self) -> Option<String> {
        self.position += 1;
        let start = self.position;
        while let Some(character) = self.peek() {
            if character.is_whitespace() || matches!(character, ',' | '}' | ']' | '[' | '{') {
                break;
            }
            self.position += 1;
        }
        (self.position > start).then(|| self.chars[start..self.position].iter().collect())
    }

    fn parse_value(&mut self, depth: usize) -> Option<Value> {
        if depth >= 512 {
            return None;
        }
        self.skip();
        match self.peek()? {
            '{' => self.parse_map(depth + 1),
            '[' => self.parse_seq(depth + 1),
            quote @ ('\'' | '"') => self.parse_quoted(quote),
            '*' => {
                self.position += 1;
                let start = self.position;
                while let Some(character) = self.peek() {
                    if character.is_whitespace() || matches!(character, ',' | '}' | ']') {
                        break;
                    }
                    self.position += 1;
                }
                if self.position == start {
                    return None;
                }
                let name: String = self.chars[start..self.position].iter().collect();
                self.anchors.get(&name).cloned()
            }
            '&' => {
                let name = self.anchor_name()?;
                self.skip();
                if self.peek().is_none() || matches!(self.peek(), Some(',' | '}' | ']')) {
                    return None;
                }
                let value = self.parse_value(depth)?;
                self.anchors.insert(name, value.clone());
                Some(value)
            }
            _ => {
                let start = self.position;
                while let Some(character) = self.peek() {
                    if matches!(character, ',' | '}' | ']') {
                        break;
                    }
                    self.position += 1;
                }
                let text: String = self.chars[start..self.position].iter().collect();
                Some(plain_scalar(text.trim()))
            }
        }
    }

    fn parse_key(&mut self) -> Option<String> {
        self.skip();
        if let Some(quote @ ('\'' | '"')) = self.peek() {
            self.position += 1;
            let mut key = String::new();
            while let Some(character) = self.peek() {
                self.position += 1;
                if character == quote {
                    if quote == '\'' && self.peek() == Some('\'') {
                        key.push('\'');
                        self.position += 1;
                        continue;
                    }
                    return Some(key);
                }
                if quote == '"' && character == '\\' {
                    let next = self.peek()?;
                    self.position += 1;
                    key.push(next);
                } else {
                    key.push(character);
                }
            }
            return None;
        }
        let start = self.position;
        while let Some(character) = self.peek() {
            if character == ':' {
                break;
            }
            self.position += 1;
        }
        let key: String = self.chars[start..self.position].iter().collect();
        Some(key.trim().to_owned())
    }

    fn parse_map(&mut self, depth: usize) -> Option<Value> {
        self.position += 1;
        let mut map = Map::new();
        loop {
            self.skip();
            if self.peek() == Some('}') {
                self.position += 1;
                return Some(Value::Object(map));
            }
            let key = self.parse_key()?;
            self.skip();
            if self.peek() != Some(':') {
                return None;
            }
            self.position += 1;
            let value = self.parse_value(depth)?;
            if map.contains_key(&key) {
                return None;
            }
            map.insert(key, value);
            self.skip();
            match self.peek() {
                Some(',') => self.position += 1,
                Some('}') => {
                    self.position += 1;
                    return Some(Value::Object(map));
                }
                _ => return None,
            }
        }
    }

    fn parse_seq(&mut self, depth: usize) -> Option<Value> {
        self.position += 1;
        let mut items = Vec::new();
        loop {
            self.skip();
            if self.peek() == Some(']') {
                self.position += 1;
                return Some(Value::Array(items));
            }
            items.push(self.parse_value(depth)?);
            self.skip();
            match self.peek() {
                Some(',') => self.position += 1,
                Some(']') => {
                    self.position += 1;
                    return Some(Value::Array(items));
                }
                _ => return None,
            }
        }
    }
}

fn flow_value(text: &str, anchors: &mut HashMap<String, Value>) -> Option<Value> {
    let mut parser = Flow::new(text, anchors);
    let value = parser.parse_value(0)?;
    parser.skip();
    if parser.position != parser.chars.len() {
        return None;
    }
    Some(value)
}

fn numeric_scalar(text: &str) -> Option<Value> {
    let lower = text.to_ascii_lowercase();
    if matches!(
        lower.as_str(),
        ".inf" | "+.inf" | "-.inf" | ".nan" | "+.nan" | "-.nan"
    ) {
        return Some(Value::Null);
    }
    let (sign, unsigned) = match text.as_bytes().first().copied() {
        Some(b'+') => (1i128, &text[1..]),
        Some(b'-') => (-1i128, &text[1..]),
        _ => (1i128, text),
    };
    let radix = if let Some(digits) = unsigned.strip_prefix("0x") {
        Some((16u32, digits))
    } else {
        unsigned.strip_prefix("0o").map(|digits| (8u32, digits))
    };
    if let Some((radix, digits)) = radix {
        if digits.is_empty() || !digits.chars().all(|character| character.is_digit(radix)) {
            return None;
        }
        let value = i128::from_str_radix(digits, radix).ok()? * sign;
        return Some(Value::from(i64::try_from(value).ok()?));
    }
    let looks_numeric = text.starts_with(|character: char| {
        character.is_ascii_digit() || matches!(character, '-' | '+' | '.')
    });
    if !looks_numeric
        || !text.chars().all(|character| {
            character.is_ascii_digit() || matches!(character, '-' | '+' | '.' | 'e' | 'E')
        })
    {
        return None;
    }
    if let Ok(integer) = text.parse::<i64>() {
        return Some(Value::from(integer));
    }
    let float = text.parse::<f64>().ok()?;
    if !float.is_finite() {
        return Some(Value::Null);
    }
    serde_json::Number::from_f64(float)
        .map(Value::Number)
        .or(Some(Value::Null))
}

fn plain_scalar(text: &str) -> Value {
    match text {
        "" | "null" | "Null" | "NULL" | "~" => Value::Null,
        "true" | "True" | "TRUE" => Value::Bool(true),
        "false" | "False" | "FALSE" => Value::Bool(false),
        _ => numeric_scalar(text).unwrap_or_else(|| Value::String(text.to_owned())),
    }
}

fn looks_like_mapping(text: &str) -> bool {
    split_key(text).is_some()
}

fn scalar_after(after: &str, anchors: &mut HashMap<String, Value>) -> Option<Value> {
    if after.starts_with(['{', '[', '\'', '"']) {
        flow_value(after, anchors)
    } else {
        Some(plain_scalar(after))
    }
}

fn parse_anchor_token(text: &str) -> Option<(String, String)> {
    let rest = text.strip_prefix('&')?;
    let end = rest
        .find(|character: char| character.is_whitespace())
        .unwrap_or(rest.len());
    if end == 0 {
        return None;
    }
    let name = rest[..end].to_owned();
    let after = rest[end..].trim().to_owned();
    Some((name, after))
}

fn alias_value(text: &str, anchors: &HashMap<String, Value>) -> Option<Value> {
    let name = text.strip_prefix('*')?.trim();
    if name.is_empty() || name.contains(char::is_whitespace) {
        return None;
    }
    anchors.get(name).cloned()
}

fn parse_block(
    lines: &[Line],
    index: &mut usize,
    indent: usize,
    depth: usize,
    anchors: &mut HashMap<String, Value>,
) -> Option<Value> {
    if depth >= 512 {
        return None;
    }
    let line = lines.get(*index)?;
    if line.indent != indent {
        return None;
    }
    if line.text == "-" || line.text.starts_with("- ") {
        parse_sequence(lines, index, indent, depth, anchors)
    } else {
        parse_mapping(lines, index, indent, depth, anchors)
    }
}

fn parse_sequence(
    lines: &[Line],
    index: &mut usize,
    indent: usize,
    depth: usize,
    anchors: &mut HashMap<String, Value>,
) -> Option<Value> {
    if depth >= 512 {
        return None;
    }
    let mut items = Vec::new();
    while let Some(line) = lines.get(*index) {
        if line.indent != indent || !(line.text == "-" || line.text.starts_with("- ")) {
            break;
        }
        let mut rest = line.text.strip_prefix('-').unwrap_or("").trim().to_owned();
        let anchor = if let Some((name, after)) = parse_anchor_token(&rest) {
            rest = after;
            Some(name)
        } else {
            None
        };
        *index += 1;
        let value = if rest.starts_with('*') {
            alias_value(&rest, anchors)?
        } else if rest.is_empty() {
            match lines.get(*index) {
                Some(next) if next.indent > indent => {
                    parse_block(lines, index, next.indent, depth + 1, anchors)?
                }
                _ => Value::Null,
            }
        } else if rest.starts_with(['{', '[']) {
            scalar_after(&rest, anchors)?
        } else if looks_like_mapping(&rest) {
            let (key, after) = split_key(&rest)?;
            let mut map = Map::new();
            let first = if after.is_empty() {
                match lines.get(*index) {
                    Some(next) if next.indent > indent => {
                        parse_block(lines, index, next.indent, depth + 1, anchors)?
                    }
                    _ => Value::Null,
                }
            } else {
                scalar_after(&after, anchors)?
            };
            map.insert(key, first);
            while let Some(next) = lines.get(*index) {
                if next.indent <= indent || next.text == "-" || next.text.starts_with("- ") {
                    break;
                }
                let before = *index;
                let nested_indent = next.indent;
                let more = parse_mapping(lines, index, nested_indent, depth + 1, anchors)?;
                if *index == before {
                    return None;
                }
                if let Value::Object(more) = more {
                    for (key, value) in more {
                        if map.contains_key(&key) {
                            return None;
                        }
                        map.insert(key, value);
                    }
                }
            }
            Value::Object(map)
        } else if rest.starts_with(['{', '[', '\'', '"']) {
            scalar_after(&rest, anchors)?
        } else {
            let mut combined = rest.clone();
            while let Some(next) = lines.get(*index) {
                if next.indent <= indent
                    || next.text == "-"
                    || next.text.starts_with("- ")
                    || looks_like_mapping(&next.text)
                {
                    break;
                }
                if !combined.is_empty() {
                    combined.push(' ');
                }
                combined.push_str(&next.text);
                *index += 1;
            }
            plain_scalar(&combined)
        };
        if let Some(name) = anchor {
            anchors.insert(name, value.clone());
        }
        items.push(value);
    }
    Some(Value::Array(items))
}

fn parse_mapping(
    lines: &[Line],
    index: &mut usize,
    indent: usize,
    depth: usize,
    anchors: &mut HashMap<String, Value>,
) -> Option<Value> {
    if depth >= 512 {
        return None;
    }
    let mut map = Map::new();
    while let Some(line) = lines.get(*index) {
        if line.indent < indent {
            break;
        }
        if line.indent > indent {
            return None;
        }
        if line.text == "-" || line.text.starts_with("- ") {
            break;
        }
        let (key, after) = split_key(&line.text)?;
        let (anchor, after) = match parse_anchor_token(&after) {
            Some((name, rest)) => (Some(name), rest),
            None => (None, after),
        };
        *index += 1;
        let value = if after.starts_with('*') {
            alias_value(&after, anchors)?
        } else if after.is_empty() {
            match lines.get(*index) {
                Some(next) if next.indent > indent => {
                    parse_block(lines, index, next.indent, depth + 1, anchors)?
                }
                Some(next)
                    if next.indent == indent
                        && (next.text == "-" || next.text.starts_with("- ")) =>
                {
                    parse_sequence(lines, index, indent, depth + 1, anchors)?
                }
                _ => Value::Null,
            }
        } else if after.starts_with(['{', '[', '\'', '"']) {
            scalar_after(&after, anchors)?
        } else {
            let mut combined = after;
            while let Some(next) = lines.get(*index) {
                if next.indent <= indent
                    || next.text == "-"
                    || next.text.starts_with("- ")
                    || looks_like_mapping(&next.text)
                {
                    break;
                }
                if !combined.is_empty() {
                    combined.push(' ');
                }
                combined.push_str(&next.text);
                *index += 1;
            }
            plain_scalar(&combined)
        };
        if let Some(name) = anchor {
            anchors.insert(name, value.clone());
        }
        if map.contains_key(&key) {
            return None;
        }
        map.insert(key, value);
    }
    Some(Value::Object(map))
}

fn parse_document(contents: &str) -> Option<Value> {
    let lines = preprocess(contents)?;
    if lines.is_empty() {
        return Some(Value::Object(Map::new()));
    }
    let mut index = 0;
    let indent = lines[0].indent;
    let mut anchors = HashMap::new();
    let value = parse_block(&lines, &mut index, indent, 0, &mut anchors)?;
    if index != lines.len() {
        return None;
    }
    Some(value)
}

pub fn parse_pnpm_lock(contents: &str, data: &mut LockData) {
    for document in split_documents(contents) {
        let Some(lock) = parse_document(&document) else {
            continue;
        };
        let Some(lock) = lock.as_object() else {
            continue;
        };
        for section in ["packages", "snapshots"] {
            for (key, entry) in js_object_entries(lock.get(section)) {
                let Some((name, version)) = package_from_pnpm_key(&key) else {
                    continue;
                };
                add_resolved(&mut data.versions, &name, &Value::String(version));
                add_edges(
                    &mut data.graph,
                    &name,
                    &[entry.get("dependencies"), entry.get("optionalDependencies")],
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn yaml_subset_flow_sequence_items_plain_brackets_and_folded_blocks() {
        let lines = preprocess("items:\n  - {a: 1}\n  - [x, y]\nbrackets: a[b]c\n").unwrap();
        let mut index = 0;
        let mut anchors = HashMap::new();
        let value = parse_block(&lines, &mut index, 0, 0, &mut anchors).unwrap();
        assert_eq!(
            value,
            json!({
                "items": [{"a": 1}, ["x", "y"]],
                "brackets": "a[b]c"
            })
        );
        assert_eq!(
            block_value(">", 0, &["  a", "    bb", "", "  cc"]).as_deref(),
            Some("a\n  bb\n\ncc\n")
        );
        assert!(!document_marker("---#bad"));
        assert!(document_marker("--- # ok"));
        assert!(
            !scan_flow("description: a[b", FlowState::default())
                .unwrap()
                .is_open()
        );
        assert!(scan_flow("description: ]", FlowState::default()).is_none());
    }
}
