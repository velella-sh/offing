//! Port of `src/usage/patterns.ts`.

/// Escapes a string so it can be used literally inside a regular expression.
pub fn escape_pattern(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        if matches!(
            character,
            '.' | '*' | '+' | '?' | '^' | '$' | '{' | '}' | '(' | ')' | '|' | '[' | ']' | '\\'
        ) {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_the_javascript_set() {
        assert_eq!(escape_pattern("a.b*c?$"), "a\\.b\\*c\\?\\$");
        assert_eq!(escape_pattern("plain-name"), "plain-name");
    }
}
