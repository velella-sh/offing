//! Port of `src/jsonc.ts`: comment and trailing-comma stripping for JSONC (the bun.lock dialect).

use crate::port::required::CoreResult;

fn is_line_break_unit(unit: Option<u16>) -> bool {
    unit == Some(b'\n' as u16) || unit == Some(b'\r' as u16)
}

/// True when the value is a JSONC line break.
pub fn is_line_break(value: Option<&str>) -> CoreResult<bool> {
    Ok(matches!(value, Some("\n") | Some("\r")))
}

fn end_of_line_comment_units(units: &[u16], start: usize) -> usize {
    let mut index = start + 2;
    while index < units.len() && !is_line_break_unit(units.get(index).copied()) {
        index += 1;
    }
    index
}

fn end_of_block_comment_units(units: &[u16], start: usize) -> usize {
    let mut index = start + 2;
    while index < units.len()
        && !(units.get(index).copied() == Some(b'*' as u16)
            && units.get(index + 1).copied() == Some(b'/' as u16))
    {
        index += 1;
    }
    (index + 2).min(units.len())
}

fn end_of_string_units(units: &[u16], start: usize) -> usize {
    let mut index = start + 1;
    while index < units.len() {
        let unit = units[index];
        if unit == b'\\' as u16 {
            index += 2;
        } else if unit == b'"' as u16 {
            return index + 1;
        } else {
            index += 1;
        }
    }
    units.len()
}

fn is_trailing_comma_units(units: &[u16], index: usize) -> bool {
    let mut cursor = index + 1;
    while cursor < units.len() {
        let unit = units[cursor];
        let next = units.get(cursor + 1).copied();
        if unit == b' ' as u16 || unit == b'\t' as u16 || is_line_break_unit(Some(unit)) {
            cursor += 1;
        } else if unit == b'/' as u16 && next == Some(b'/' as u16) {
            cursor = end_of_line_comment_units(units, cursor);
        } else if unit == b'/' as u16 && next == Some(b'*' as u16) {
            cursor = end_of_block_comment_units(units, cursor);
        } else {
            return unit == b'}' as u16 || unit == b']' as u16;
        }
    }
    false
}

fn index_of_f64(value: f64) -> usize {
    if value.is_finite() && value > 0.0 {
        value as usize
    } else {
        0
    }
}

pub fn end_of_line_comment(contents: &str, start: f64) -> CoreResult<f64> {
    let units: Vec<u16> = contents.encode_utf16().collect();
    Ok(end_of_line_comment_units(&units, index_of_f64(start)) as f64)
}

pub fn end_of_block_comment(contents: &str, start: f64) -> CoreResult<f64> {
    let units: Vec<u16> = contents.encode_utf16().collect();
    Ok(end_of_block_comment_units(&units, index_of_f64(start)) as f64)
}

pub fn end_of_string(contents: &str, start: f64) -> CoreResult<f64> {
    let units: Vec<u16> = contents.encode_utf16().collect();
    Ok(end_of_string_units(&units, index_of_f64(start)) as f64)
}

pub fn is_trailing_comma(contents: &str, index: f64) -> CoreResult<bool> {
    let units: Vec<u16> = contents.encode_utf16().collect();
    Ok(is_trailing_comma_units(&units, index_of_f64(index)))
}

/// Strips comments and trailing commas while preserving line breaks and string contents.
pub fn strip_jsonc(contents: &str) -> CoreResult<String> {
    let units: Vec<u16> = contents.encode_utf16().collect();
    let mut result: Vec<u16> = Vec::with_capacity(units.len());
    let mut index = 0;
    while index < units.len() {
        let unit = units[index];
        let next = units.get(index + 1).copied();
        if unit == b'"' as u16 {
            let end = end_of_string_units(&units, index);
            result.extend_from_slice(&units[index..end]);
            index = end;
        } else if unit == b'/' as u16 && next == Some(b'/' as u16) {
            index = end_of_line_comment_units(&units, index);
        } else if unit == b'/' as u16 && next == Some(b'*' as u16) {
            let end = end_of_block_comment_units(&units, index);
            for &part in &units[index..end] {
                if is_line_break_unit(Some(part)) {
                    result.push(part);
                }
            }
            index = end;
        } else {
            if unit == b',' as u16 && is_trailing_comma_units(&units, index) {
                result.push(b' ' as u16);
            } else {
                result.push(unit);
            }
            index += 1;
        }
    }
    Ok(String::from_utf16_lossy(&result))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_comments_and_trailing_commas_only() {
        assert_eq!(
            strip_jsonc("{\n  // note\n  \"a\": 1, /* c */\n  \"b\": [1, 2,],\n}").unwrap(),
            "{\n  \n  \"a\": 1, \n  \"b\": [1, 2 ] \n}"
        );
        assert_eq!(
            strip_jsonc("\"// not a comment\"").unwrap(),
            "\"// not a comment\""
        );
        assert!(is_trailing_comma("{\"a\":1, /*x*/ }", 6.0).unwrap());
        assert_eq!(strip_jsonc("1 /* open").unwrap(), "1 ");
        assert_eq!(strip_jsonc("1 // open").unwrap(), "1 ");
        assert_eq!(strip_jsonc("\"open").unwrap(), "\"open");
        let stripped = strip_jsonc("{ // note\n\"a\": 1, /* one\ntwo */ \"b\": 2 }").unwrap();
        assert_eq!(stripped.split('\n').count(), 3);
    }
}
