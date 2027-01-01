//! Package-local TOML reader used by the Python detector (`smol-toml` subset).
//!
//! Models the values the detector reads: strings, booleans, numbers, arrays, inline tables and
//! tables/arrays of tables. Dates and times serialize like `smol-toml`'s `TomlDate.toJSON()`.

use crate::port::detectors::package_support::number_value;
use serde_json::{Map, Value};
use std::collections::HashSet;

struct TomlParser {
    chars: Vec<char>,
    position: usize,
    max_depth: usize,
    drop_unsafe: bool,
    implicit_tables: HashSet<Vec<String>>,
    defined_tables: HashSet<Vec<String>>,
    assigned_values: HashSet<Vec<String>>,
    sealed_prefixes: HashSet<Vec<String>>,
}

pub const TOML_DATE_MARKER: &str = "$offingTomlDate";

fn date_value(text: String) -> Value {
    let mut map = Map::new();
    map.insert(TOML_DATE_MARKER.to_owned(), Value::String(text));
    Value::Object(map)
}

fn unsafe_key_path(path: &[String]) -> bool {
    path.iter()
        .any(|segment| segment == "__proto__" || segment == "constructor")
}

type TomlResult<T> = Result<T, ()>;

const MAX_SAFE_INTEGER: i128 = 9_007_199_254_740_991;

fn has_any_prefix(set: &HashSet<Vec<String>>, path: &[String]) -> bool {
    let mut prefix = Vec::with_capacity(path.len());
    for part in path {
        prefix.push(part.clone());
        if set.contains(&prefix) {
            return true;
        }
    }
    false
}

fn is_digits(bytes: &[u8]) -> bool {
    !bytes.is_empty() && bytes.iter().all(u8::is_ascii_digit)
}

fn parse_two_digits(bytes: &[u8]) -> Option<u32> {
    if bytes.len() != 2 || !is_digits(bytes) {
        return None;
    }
    Some(u32::from(bytes[0] - b'0') * 10 + u32::from(bytes[1] - b'0'))
}

fn has_date_prefix(token: &str) -> bool {
    let bytes = token.as_bytes();
    bytes.len() >= 10
        && is_digits(&bytes[0..4])
        && bytes[4] == b'-'
        && is_digits(&bytes[5..7])
        && bytes[7] == b'-'
        && is_digits(&bytes[8..10])
}

fn is_leap(year: u32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap(year) => 29,
        _ => 28,
    }
}

fn rolled_date(token: &str) -> Option<(u32, u32, u32)> {
    if token.len() != 10 || !has_date_prefix(token) {
        return None;
    }
    let bytes = token.as_bytes();
    let year: u32 = token[0..4].parse().ok()?;
    let mut month = parse_two_digits(&bytes[5..7])?;
    let mut day = parse_two_digits(&bytes[8..10])?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    while day > days_in_month(year, month) {
        day -= days_in_month(year, month);
        month += 1;
        if month > 12 {
            month = 1;
        }
    }
    Some((year, month, day))
}

fn parse_time_core(token: &str) -> Option<(u32, u32, u32, String)> {
    let bytes = token.as_bytes();
    if bytes.len() < 5 || bytes[2] != b':' {
        return None;
    }
    let hour = parse_two_digits(&bytes[0..2])?;
    let minute = parse_two_digits(&bytes[3..5])?;
    if hour > 23 || minute > 59 {
        return None;
    }
    let mut second = 0;
    let mut millis = "000".to_owned();
    if bytes.len() > 5 {
        if bytes[5] != b':' || bytes.len() < 8 {
            return None;
        }
        second = parse_two_digits(&bytes[6..8])?;
        if second > 59 {
            return None;
        }
        if bytes.len() > 8 {
            if bytes[8] != b'.' {
                return None;
            }
            let fraction = &bytes[9..];
            if fraction.is_empty() || !is_digits(fraction) {
                return None;
            }
            let mut digits: String = fraction.iter().take(3).map(|byte| *byte as char).collect();
            while digits.len() < 3 {
                digits.push('0');
            }
            millis = digits;
        }
    }
    Some((
        hour,
        minute,
        second,
        format!("{hour:02}:{minute:02}:{second:02}.{millis}"),
    ))
}

fn split_offset(token: &str) -> Option<(&str, String)> {
    if let Some(stripped) = token.strip_suffix(['Z', 'z']) {
        return Some((stripped, "Z".to_owned()));
    }
    if let Some(index) = token.rfind(['+', '-']) {
        if index == 0 {
            return None;
        }
        let offset = &token[index..];
        let bytes = offset.as_bytes();
        if bytes.len() != 6 || bytes[3] != b':' {
            return None;
        }
        let hour = parse_two_digits(&bytes[1..3])?;
        let minute = parse_two_digits(&bytes[4..6])?;
        if hour > 23 || minute > 59 {
            return None;
        }
        return Some((&token[..index], offset.to_owned()));
    }
    None
}

fn parse_date_time(token: &str) -> Option<String> {
    if !has_date_prefix(token) {
        return None;
    }
    let (year, month, day) = rolled_date(&token[..10])?;
    let date = format!("{year:04}-{month:02}-{day:02}");
    if token.len() == 10 {
        return Some(date);
    }
    if !matches!(token.as_bytes()[10], b'T' | b't') {
        return None;
    }
    let body = &token[11..];
    let (time, offset) = match split_offset(body) {
        Some((time, offset)) => (time, Some(offset)),
        None => (body, None),
    };
    let (_, _, _, time) = parse_time_core(time)?;
    let suffix = offset.unwrap_or_default();
    Some(format!("{date}T{time}{suffix}"))
}

fn parse_local_time(token: &str) -> Option<String> {
    let (_, _, _, time) = parse_time_core(token)?;
    Some(time)
}

fn valid_digit_run(text: &str, radix: u32) -> bool {
    if text.is_empty() || text.starts_with('_') || text.ends_with('_') {
        return false;
    }
    let mut previous_underscore = false;
    for character in text.chars() {
        if character == '_' {
            if previous_underscore {
                return false;
            }
            previous_underscore = true;
            continue;
        }
        if character.to_digit(radix).is_none() {
            return false;
        }
        previous_underscore = false;
    }
    true
}

fn parse_integer(token: &str) -> Option<Value> {
    let (sign, rest) = match token.as_bytes().first().copied() {
        Some(b'+') => (1i64, &token[1..]),
        Some(b'-') => (-1i64, &token[1..]),
        _ => (1i64, token),
    };
    if rest.is_empty() {
        return None;
    }
    let radix = if token.starts_with(['+', '-']) {
        None
    } else if let Some(digits) = rest.strip_prefix("0x") {
        Some((16, digits))
    } else if let Some(digits) = rest.strip_prefix("0o") {
        Some((8, digits))
    } else {
        rest.strip_prefix("0b").map(|digits| (2, digits))
    };
    if let Some((radix, digits)) = radix {
        if !valid_digit_run(digits, radix) {
            return None;
        }
        let clean: String = digits
            .chars()
            .filter(|character| *character != '_')
            .collect();
        let value = u64::from_str_radix(&clean, radix).ok()?;
        if i128::from(value) > MAX_SAFE_INTEGER {
            return None;
        }
        return Some(Value::from(value));
    }
    if !valid_digit_run(rest, 10) {
        return None;
    }
    let digits: String = rest.chars().filter(|character| *character != '_').collect();
    if digits.len() > 1 && digits.starts_with('0') {
        return None;
    }
    let value: i128 = digits.parse().ok()?;
    let signed = if sign < 0 { -value } else { value };
    if signed.abs() > MAX_SAFE_INTEGER {
        return None;
    }
    let value = i64::try_from(signed).ok()?;
    Some(Value::from(value))
}

fn parse_float(token: &str) -> Option<Value> {
    let (mantissa, exponent) = match token.find(['e', 'E']) {
        Some(index) => (&token[..index], Some(&token[index + 1..])),
        None => (token, None),
    };
    let (integer_part, fraction) = match mantissa.split_once('.') {
        Some((integer, fraction)) => (integer, Some(fraction)),
        None => (mantissa, None),
    };
    if exponent.is_none() && fraction.is_none() {
        return None;
    }
    let (sign, integer) = match integer_part.as_bytes().first().copied() {
        Some(b'+') => ("+", &integer_part[1..]),
        Some(b'-') => ("-", &integer_part[1..]),
        _ => ("", integer_part),
    };
    if !valid_digit_run(integer, 10) {
        return None;
    }
    let integer_clean: String = integer
        .chars()
        .filter(|character| *character != '_')
        .collect();
    if integer_clean.len() > 1 && integer_clean.starts_with('0') {
        return None;
    }
    let mut clean = format!("{sign}{integer_clean}");
    if let Some(fraction) = fraction {
        if !valid_digit_run(fraction, 10) {
            return None;
        }
        let fraction_clean: String = fraction
            .chars()
            .filter(|character| *character != '_')
            .collect();
        clean.push('.');
        clean.push_str(&fraction_clean);
    }
    if let Some(exponent) = exponent {
        let (exponent_sign, exponent_digits) = match exponent.as_bytes().first().copied() {
            Some(b'+') => ("+", &exponent[1..]),
            Some(b'-') => ("-", &exponent[1..]),
            _ => ("", exponent),
        };
        if !valid_digit_run(exponent_digits, 10) {
            return None;
        }
        let digits: String = exponent_digits
            .chars()
            .filter(|character| *character != '_')
            .collect();
        clean.push('e');
        clean.push_str(exponent_sign);
        clean.push_str(&digits);
    }
    let value: f64 = clean.parse().ok()?;
    if !value.is_finite() {
        return Some(Value::Null);
    }
    Some(number_value(value))
}

impl TomlParser {
    fn new(text: &str, max_depth: usize, drop_unsafe: bool) -> Self {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        Self {
            chars: text.chars().collect(),
            position: 0,
            max_depth,
            drop_unsafe,
            implicit_tables: HashSet::new(),
            defined_tables: HashSet::new(),
            assigned_values: HashSet::new(),
            sealed_prefixes: HashSet::new(),
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.position).copied()
    }

    fn peek_at(&self, offset: usize) -> Option<char> {
        self.chars.get(self.position + offset).copied()
    }

    fn next(&mut self) -> Option<char> {
        let character = self.peek();
        if character.is_some() {
            self.position += 1;
        }
        character
    }

    fn skip_spaces(&mut self) {
        while matches!(self.peek(), Some(' ' | '\t')) {
            self.position += 1;
        }
    }

    fn skip_comment(&mut self) -> TomlResult<()> {
        if self.peek() != Some('#') {
            return Ok(());
        }
        while let Some(character) = self.peek() {
            if character == '\n' {
                break;
            }
            if character == '\r' {
                if self.peek_at(1) == Some('\n') {
                    break;
                }
                return Err(());
            }
            if (character < '\u{20}' && character != '\t') || character == '\u{7f}' {
                return Err(());
            }
            self.position += 1;
        }
        Ok(())
    }

    fn skip_ws_newlines_comments(&mut self) -> TomlResult<()> {
        loop {
            match self.peek() {
                Some(' ' | '\t' | '\n') => self.position += 1,
                Some('\r') => {
                    if self.peek_at(1) == Some('\n') {
                        self.position += 2;
                    } else {
                        return Err(());
                    }
                }
                Some('#') => self.skip_comment()?,
                _ => break,
            }
        }
        Ok(())
    }

    fn consume_line_end(&mut self) -> TomlResult<()> {
        self.skip_spaces();
        self.skip_comment()?;
        match self.peek() {
            None => Ok(()),
            Some('\n') => {
                self.position += 1;
                Ok(())
            }
            Some('\r') => {
                if self.peek_at(1) == Some('\n') {
                    self.position += 2;
                    Ok(())
                } else {
                    Err(())
                }
            }
            _ => Err(()),
        }
    }

    fn parse_document(&mut self) -> TomlResult<Value> {
        let mut root = Value::Object(Map::new());
        let mut current_path: Vec<String> = Vec::new();
        loop {
            self.skip_ws_newlines_comments()?;
            if self.position >= self.chars.len() {
                break;
            }
            if self.peek() == Some('[') {
                self.next();
                let array = if self.peek() == Some('[') {
                    self.next();
                    true
                } else {
                    false
                };
                let path = self.parse_key_path()?;
                self.skip_spaces();
                if self.next() != Some(']') {
                    return Err(());
                }
                if array && self.next() != Some(']') {
                    return Err(());
                }
                self.consume_line_end()?;
                if self.drop_unsafe && unsafe_key_path(&path) {
                    current_path = path;
                    continue;
                }
                if has_any_prefix(&self.sealed_prefixes, &path)
                    || self.implicit_tables.contains(&path)
                {
                    return Err(());
                }
                if array {
                    if self.assigned_values.contains(&path) {
                        return Err(());
                    }
                    self.defined_tables
                        .retain(|entry| !entry.starts_with(&path));
                    self.implicit_tables
                        .retain(|entry| !entry.starts_with(&path));
                    self.assigned_values
                        .retain(|entry| !entry.starts_with(&path));
                    self.sealed_prefixes
                        .retain(|entry| !entry.starts_with(&path));
                } else if !self.defined_tables.insert(path.clone()) {
                    return Err(());
                }
                define_table(&mut root, &path, array)?;
                current_path = path;
            } else {
                let key_path = self.parse_key_path()?;
                self.skip_spaces();
                if self.next() != Some('=') {
                    return Err(());
                }
                self.skip_spaces();
                let value = self.parse_value(0)?;
                self.consume_line_end()?;
                let mut full_path = current_path.clone();
                full_path.extend(key_path.iter().cloned());
                if self.drop_unsafe && unsafe_key_path(&full_path) {
                    continue;
                }
                if has_any_prefix(&self.sealed_prefixes, &full_path)
                    || self.assigned_values.contains(&full_path)
                {
                    return Err(());
                }
                for prefix_len in (current_path.len() + 1)..full_path.len() {
                    let prefix = full_path[..prefix_len].to_vec();
                    if self.defined_tables.contains(&prefix) {
                        return Err(());
                    }
                    self.implicit_tables.insert(prefix);
                }
                self.assigned_values.insert(full_path.clone());
                if value.is_object() {
                    self.sealed_prefixes.insert(full_path);
                }
                insert_value_at(&mut root, &current_path, &key_path, value)?;
            }
        }
        Ok(root)
    }

    fn parse_key_path(&mut self) -> TomlResult<Vec<String>> {
        let mut segments = Vec::new();
        loop {
            self.skip_spaces();
            segments.push(self.parse_key_segment()?);
            self.skip_spaces();
            if self.peek() == Some('.') {
                self.next();
            } else {
                break;
            }
        }
        Ok(segments)
    }

    fn parse_key_segment(&mut self) -> TomlResult<String> {
        match self.peek() {
            Some('"') => self.parse_basic_string(),
            Some('\'') => self.parse_literal_string(),
            Some(character)
                if character.is_ascii_alphanumeric() || character == '_' || character == '-' =>
            {
                let mut key = String::new();
                while let Some(character) = self.peek() {
                    if character.is_ascii_alphanumeric() || character == '_' || character == '-' {
                        key.push(character);
                        self.position += 1;
                    } else {
                        break;
                    }
                }
                Ok(key)
            }
            _ => Err(()),
        }
    }

    fn parse_basic_string(&mut self) -> TomlResult<String> {
        if self.next() != Some('"') {
            return Err(());
        }
        let mut output = String::new();
        loop {
            match self.next() {
                None | Some('\n') | Some('\r') => return Err(()),
                Some('"') => return Ok(output),
                Some('\\') => {
                    let escaped = self.next().ok_or(())?;
                    output.push_str(&self.decode_escape(escaped)?);
                }
                Some(character) => {
                    if (character < '\u{20}' && character != '\t') || character == '\u{7f}' {
                        return Err(());
                    }
                    output.push(character);
                }
            }
        }
    }

    fn parse_literal_string(&mut self) -> TomlResult<String> {
        if self.next() != Some('\'') {
            return Err(());
        }
        let mut output = String::new();
        loop {
            match self.next() {
                None | Some('\n') | Some('\r') => return Err(()),
                Some('\'') => return Ok(output),
                Some(character) => {
                    if (character < '\u{20}' && character != '\t') || character == '\u{7f}' {
                        return Err(());
                    }
                    output.push(character);
                }
            }
        }
    }

    fn skip_line_continuation(&mut self) -> TomlResult<()> {
        if matches!(self.peek(), Some(' ' | '\t')) {
            while matches!(self.peek(), Some(' ' | '\t')) {
                self.position += 1;
            }
            if !matches!(self.peek(), Some('\n' | '\r')) {
                return Err(());
            }
        }
        match self.next() {
            Some('\r') => {
                if self.peek() == Some('\n') {
                    self.next();
                } else {
                    return Err(());
                }
            }
            Some('\n') => {}
            _ => return Err(()),
        }
        loop {
            match self.peek() {
                Some(' ' | '\t' | '\n') => self.position += 1,
                Some('\r') => {
                    if self.peek_at(1) == Some('\n') {
                        self.position += 2;
                    } else {
                        return Err(());
                    }
                }
                _ => break,
            }
        }
        Ok(())
    }

    fn parse_multiline_basic(&mut self) -> TomlResult<String> {
        self.position += 3;
        if self.peek() == Some('\n') {
            self.next();
        } else if self.peek() == Some('\r') && self.peek_at(1) == Some('\n') {
            self.position += 2;
        }
        let mut output = String::new();
        loop {
            if self.peek() == Some('"') {
                let mut count = 0;
                while self.peek_at(count) == Some('"') {
                    count += 1;
                }
                if count >= 3 {
                    if count > 5 {
                        return Err(());
                    }
                    for _ in 0..(count - 3) {
                        output.push('"');
                    }
                    self.position += count;
                    return Ok(output);
                }
                for _ in 0..count {
                    output.push('"');
                }
                self.position += count;
                continue;
            }
            match self.next().ok_or(())? {
                '\\' => {
                    let next = self.peek().ok_or(())?;
                    if matches!(next, '\n' | '\r' | ' ' | '\t') {
                        self.skip_line_continuation()?;
                    } else {
                        self.next();
                        output.push_str(&self.decode_escape(next)?);
                    }
                }
                character => {
                    if character == '\r' {
                        if self.peek() != Some('\n') {
                            return Err(());
                        }
                    } else if (character < '\u{20}' && !matches!(character, '\t' | '\n'))
                        || character == '\u{7f}'
                    {
                        return Err(());
                    }
                    output.push(character);
                }
            }
        }
    }

    fn parse_multiline_literal(&mut self) -> TomlResult<String> {
        self.position += 3;
        if self.peek() == Some('\n') {
            self.next();
        } else if self.peek() == Some('\r') && self.peek_at(1) == Some('\n') {
            self.position += 2;
        }
        let mut output = String::new();
        loop {
            if self.peek() == Some('\'') {
                let mut count = 0;
                while self.peek_at(count) == Some('\'') {
                    count += 1;
                }
                if count >= 3 {
                    if count > 5 {
                        return Err(());
                    }
                    for _ in 0..(count - 3) {
                        output.push('\'');
                    }
                    self.position += count;
                    return Ok(output);
                }
                for _ in 0..count {
                    output.push('\'');
                }
                self.position += count;
                continue;
            }
            let character = self.next().ok_or(())?;
            if character == '\r' {
                if self.peek() != Some('\n') {
                    return Err(());
                }
            } else if (character < '\u{20}' && !matches!(character, '\t' | '\n'))
                || character == '\u{7f}'
            {
                return Err(());
            }
            output.push(character);
        }
    }

    fn decode_escape(&mut self, escaped: char) -> TomlResult<String> {
        let simple = match escaped {
            'b' => Some('\u{8}'),
            't' => Some('\t'),
            'n' => Some('\n'),
            'f' => Some('\u{c}'),
            'r' => Some('\r'),
            'e' => Some('\u{1b}'),
            '"' => Some('"'),
            '\\' => Some('\\'),
            _ => None,
        };
        if let Some(character) = simple {
            return Ok(character.to_string());
        }
        if escaped == 'x' {
            let mut value = 0u32;
            for _ in 0..2 {
                let digit = self.next().ok_or(())?.to_digit(16).ok_or(())?;
                value = value * 16 + digit;
            }
            return Ok(char::from_u32(value).ok_or(())?.to_string());
        }
        let digits = match escaped {
            'u' => 4,
            'U' => 8,
            _ => return Err(()),
        };
        let mut value = 0u32;
        for _ in 0..digits {
            let digit = self.next().ok_or(())?.to_digit(16).ok_or(())?;
            value = value * 16 + digit;
        }
        let character = char::from_u32(value).ok_or(())?;
        Ok(character.to_string())
    }

    fn parse_value(&mut self, depth: usize) -> TomlResult<Value> {
        self.skip_spaces();
        if depth >= self.max_depth && matches!(self.peek(), Some('[' | '{')) {
            return Err(());
        }
        match self.peek() {
            Some('"') => {
                if self.peek_at(1) == Some('"') && self.peek_at(2) == Some('"') {
                    Ok(Value::String(self.parse_multiline_basic()?))
                } else {
                    Ok(Value::String(self.parse_basic_string()?))
                }
            }
            Some('\'') => {
                if self.peek_at(1) == Some('\'') && self.peek_at(2) == Some('\'') {
                    Ok(Value::String(self.parse_multiline_literal()?))
                } else {
                    Ok(Value::String(self.parse_literal_string()?))
                }
            }
            Some('[') => self.parse_array(depth + 1),
            Some('{') => self.parse_inline_table(depth + 1),
            Some(_) => self.parse_scalar(),
            None => Err(()),
        }
    }

    fn parse_scalar(&mut self) -> TomlResult<Value> {
        let start = self.position;
        while let Some(character) = self.peek() {
            if matches!(character, ' ' | '\t' | '\r' | '\n' | ',' | ']' | '}' | '#') {
                break;
            }
            self.position += 1;
        }
        if self.position == start {
            return Err(());
        }
        let token: String = self.chars[start..self.position].iter().collect();
        match token.as_str() {
            "true" => return Ok(Value::Bool(true)),
            "false" => return Ok(Value::Bool(false)),
            "inf" | "+inf" | "-inf" | "nan" | "+nan" | "-nan" => {
                return Ok(Value::Null);
            }
            _ => {}
        }
        if has_date_prefix(&token) {
            if token.len() == 10
                && self.peek() == Some(' ')
                && self
                    .peek_at(1)
                    .is_some_and(|character| character.is_ascii_digit())
            {
                self.next();
                let time_start = self.position;
                while let Some(character) = self.peek() {
                    if matches!(character, ' ' | '\t' | '\r' | '\n' | ',' | ']' | '}' | '#') {
                        break;
                    }
                    self.position += 1;
                }
                let time: String = self.chars[time_start..self.position].iter().collect();
                let (year, month, day) = rolled_date(&token).ok_or(())?;
                let (time, offset) = match split_offset(&time) {
                    Some((time, offset)) => (time, Some(offset)),
                    None => (time.as_str(), None),
                };
                let (_, _, _, time) = parse_time_core(time).ok_or(())?;
                return Ok(date_value(format!(
                    "{year:04}-{month:02}-{day:02}T{time}{}",
                    offset.unwrap_or_default()
                )));
            }
            return parse_date_time(&token).map(date_value).ok_or(());
        }
        if token.contains(':') {
            return parse_local_time(&token).map(date_value).ok_or(());
        }
        if token.as_bytes().first().is_some_and(u8::is_ascii_digit) && token.contains(['T', 't']) {
            return Err(());
        }
        let bytes = token.as_bytes();
        if bytes.iter().enumerate().any(|(index, byte)| {
            *byte == b'-' && index > 0 && !matches!(bytes[index - 1], b'e' | b'E')
        }) {
            return Err(());
        }
        parse_integer(&token)
            .or_else(|| parse_float(&token))
            .ok_or(())
    }

    fn parse_array(&mut self, depth: usize) -> TomlResult<Value> {
        if self.next() != Some('[') {
            return Err(());
        }
        let mut items = Vec::new();
        loop {
            self.skip_ws_newlines_comments()?;
            if self.peek() == Some(']') {
                self.next();
                return Ok(Value::Array(items));
            }
            if self.position >= self.chars.len() {
                return Err(());
            }
            items.push(self.parse_value(depth)?);
            self.skip_ws_newlines_comments()?;
            match self.peek() {
                Some(',') => {
                    self.next();
                }
                Some(']') => {
                    self.next();
                    return Ok(Value::Array(items));
                }
                _ => return Err(()),
            }
        }
    }

    fn parse_inline_table(&mut self, depth: usize) -> TomlResult<Value> {
        if self.next() != Some('{') {
            return Err(());
        }
        let mut map = Map::new();
        let mut sealed = HashSet::new();
        loop {
            self.skip_ws_newlines_comments()?;
            if self.peek() == Some('}') {
                self.next();
                return Ok(Value::Object(map));
            }
            let key_path = self.parse_key_path()?;
            self.skip_spaces();
            if self.next() != Some('=') {
                return Err(());
            }
            self.skip_spaces();
            let value = self.parse_value(depth)?;
            if !(self.drop_unsafe && unsafe_key_path(&key_path)) {
                insert_inline_map(&mut map, &key_path, value, &mut sealed)?;
            }
            self.skip_ws_newlines_comments()?;
            match self.peek() {
                Some(',') => {
                    self.next();
                }
                Some('}') => {
                    self.next();
                    return Ok(Value::Object(map));
                }
                _ => return Err(()),
            }
        }
    }
}

fn navigate<'a>(
    mut node: &'a mut Value,
    segments: &[String],
) -> TomlResult<&'a mut Map<String, Value>> {
    for segment in segments {
        let map = match node {
            Value::Object(map) => map,
            Value::Array(items) => match items.last_mut() {
                Some(Value::Object(map)) => map,
                _ => return Err(()),
            },
            _ => return Err(()),
        };
        node = map
            .entry(segment.clone())
            .or_insert_with(|| Value::Object(Map::new()));
    }
    match node {
        Value::Object(map) => Ok(map),
        Value::Array(items) => match items.last_mut() {
            Some(Value::Object(map)) => Ok(map),
            _ => Err(()),
        },
        _ => Err(()),
    }
}

fn define_table(root: &mut Value, path: &[String], array: bool) -> TomlResult<()> {
    let Some((last, parents)) = path.split_last() else {
        return Err(());
    };
    if array {
        let parent = navigate(root, parents)?;
        let entry = parent
            .entry(last.clone())
            .or_insert_with(|| Value::Array(Vec::new()));
        match entry {
            Value::Array(items) => {
                items.push(Value::Object(Map::new()));
                Ok(())
            }
            _ => Err(()),
        }
    } else {
        let parent = navigate(root, parents)?;
        match parent.entry(last.clone()) {
            serde_json::map::Entry::Occupied(mut entry) => match entry.get_mut() {
                Value::Object(_) => Ok(()),
                _ => Err(()),
            },
            serde_json::map::Entry::Vacant(entry) => {
                entry.insert(Value::Object(Map::new()));
                Ok(())
            }
        }
    }
}

fn insert_inline_map(
    map: &mut Map<String, Value>,
    key_path: &[String],
    value: Value,
    sealed: &mut HashSet<Vec<String>>,
) -> TomlResult<()> {
    if key_path.is_empty() || has_any_prefix(sealed, key_path) {
        return Err(());
    }
    let full_path = key_path.to_vec();
    let mut current = map;
    for segment in &key_path[..key_path.len() - 1] {
        let entry = current
            .entry(segment.clone())
            .or_insert_with(|| Value::Object(Map::new()));
        current = match entry {
            Value::Object(inner) => inner,
            _ => return Err(()),
        };
    }
    let last = &key_path[key_path.len() - 1];
    if current.contains_key(last) {
        return Err(());
    }
    let is_object = value.is_object();
    current.insert(last.clone(), value);
    if is_object {
        sealed.insert(full_path);
    }
    Ok(())
}

fn insert_into_map(
    map: &mut Map<String, Value>,
    key_path: &[String],
    value: Value,
) -> TomlResult<()> {
    if key_path.is_empty() {
        return Err(());
    }
    let mut current = map;
    for segment in &key_path[..key_path.len() - 1] {
        let entry = current
            .entry(segment.clone())
            .or_insert_with(|| Value::Object(Map::new()));
        current = match entry {
            Value::Object(inner) => inner,
            _ => return Err(()),
        };
    }
    let last = &key_path[key_path.len() - 1];
    if current.contains_key(last) {
        return Err(());
    }
    current.insert(last.clone(), value);
    Ok(())
}

fn insert_value_at(
    root: &mut Value,
    table_path: &[String],
    key_path: &[String],
    value: Value,
) -> TomlResult<()> {
    if key_path.is_empty() {
        return Err(());
    }
    let table = navigate(root, table_path)?;
    insert_into_map(table, key_path, value)
}

pub fn parse_toml(text: &str) -> Option<Value> {
    TomlParser::new(text, 1000, false).parse_document().ok()
}

pub fn parse_toml_with_options(text: &str, max_depth: usize, drop_unsafe: bool) -> Option<Value> {
    TomlParser::new(text, max_depth, drop_unsafe)
        .parse_document()
        .ok()
}
