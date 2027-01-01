//! Port of `src/usage/dart.ts`.

use crate::port::required::CoreResult;
use crate::port::usage::imports::{Binding, ImportReference};
use crate::port::usage::support::{find_utf16, regex, trim};

/// The line at `index`; a missing line contributes nothing.
pub fn line_at(lines: &[String], index: usize) -> String {
    lines.get(index).cloned().unwrap_or_default()
}

/// The first `/`-separated segment of a Dart package URI, or the empty string.
pub fn first_segment(value: &str) -> String {
    value.split('/').next().unwrap_or("").to_owned()
}

fn strip_line_comments(text: &str) -> String {
    let characters: Vec<char> = text.chars().collect();
    let mut output = String::new();
    let mut index = 0usize;
    while index < characters.len() {
        let character = characters[index];
        if character == '/' && characters.get(index + 1) == Some(&'/') {
            index += 2;
            while index < characters.len()
                && !matches!(characters[index], '\n' | '\r' | '\u{2028}' | '\u{2029}')
            {
                index += 1;
            }
            continue;
        }
        output.push(character);
        index += 1;
    }
    output
}

fn valid_dart_identifier(value: &str) -> bool {
    let mut characters = value.chars();
    let Some(first) = characters.next() else {
        return false;
    };
    (first.is_ascii_alphabetic() || first == '_')
        && characters.all(|character| character.is_ascii_alphanumeric() || character == '_')
}

/// Dart `import` directives.
pub fn dart_imports(lines: &[String], masked_lines: &[String]) -> CoreResult<Vec<ImportReference>> {
    let entry = regex(r#"^\s*import\s*(['"])((?:package|dart):[^'"]+)\1([^;]*);"#)?;
    let import_hint = regex(r"^\s*import(?![A-Za-z0-9_])")?;
    let prefix_pattern = regex(r"(?<![A-Za-z0-9_])(?:deferred\s+)?as\s+([A-Za-z_][A-Za-z0-9_]*)")?;
    let shown_pattern =
        regex(r"(?<![A-Za-z0-9_])show\s+([^;]*?)(?:(?<![A-Za-z0-9_])hide(?![A-Za-z0-9_])|$)")?;
    let mut references = Vec::new();
    for (index, masked) in masked_lines.iter().enumerate() {
        if !import_hint.is_match(masked).unwrap_or(false) {
            continue;
        }
        let original = line_at(lines, index);
        let mut directive = original.clone();
        let mut next = index + 1;
        while !directive.contains(';') && next < lines.len() && next < index + 8 {
            directive.push(' ');
            directive.push_str(trim(&line_at(lines, next)));
            next += 1;
        }
        let Some(captured) = entry.captures(&directive).ok().flatten() else {
            continue;
        };
        let Some(uri_match) = captured.get(2) else {
            continue;
        };
        let uri = uri_match.as_str().to_owned();
        let module = if uri.starts_with("dart:") {
            uri.clone()
        } else {
            first_segment(uri.get("package:".len()..).unwrap_or(""))
        };
        if module.is_empty() {
            continue;
        }
        let clauses_raw = captured.get(3).map(|value| value.as_str()).unwrap_or("");
        let clauses = strip_line_comments(clauses_raw);
        let mut bindings: Vec<Binding> = Vec::new();
        let prefix_found = prefix_pattern
            .captures(&clauses)
            .ok()
            .flatten()
            .and_then(|found| found.get(1).map(|value| value.as_str().to_owned()));
        if let Some(prefix) = prefix_found {
            bindings.push(Binding {
                module: module.clone(),
                local: prefix,
                imported: "*".to_owned(),
            });
        } else if let Some(shown) = shown_pattern.captures(&clauses).ok().flatten()
            && let Some(names) = shown.get(1)
        {
            for name in names.as_str().split(',') {
                let trimmed = trim(name);
                if valid_dart_identifier(trimmed) {
                    bindings.push(Binding {
                        module: module.clone(),
                        local: trimmed.to_owned(),
                        imported: trimmed.to_owned(),
                    });
                }
            }
        }
        let column = find_utf16(&original, "import", 0)
            .map(|value| value as f64)
            .unwrap_or(0.0);
        references.push(ImportReference {
            module,
            line: (index + 1) as f64,
            column,
            bindings,
        });
    }
    Ok(references)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_multiline_directives_and_clauses() {
        let lines = vec![
            "import 'package:http/http.dart'".to_owned(),
            "  as http show Client, // trailing".to_owned(),
            "  Response;".to_owned(),
            "import 'dart:math';".to_owned(),
            "import 'package:foo/bar.dart' show A hide B;".to_owned(),
        ];
        let masked = lines.clone();
        let imports = dart_imports(&lines, &masked).unwrap();
        assert_eq!(imports.len(), 3);
        assert_eq!(imports[0].module, "http");
        assert_eq!(imports[0].line, 1.0);
        assert_eq!(imports[0].bindings.len(), 1);
        assert_eq!(imports[0].bindings[0].local, "http");
        assert_eq!(imports[1].module, "dart:math");
        assert_eq!(imports[2].module, "foo");
        assert_eq!(imports[2].bindings.len(), 1);
        assert_eq!(imports[2].bindings[0].local, "A");
    }

    #[test]
    fn ignores_relative_and_quoted_comment_imports() {
        let lines = vec![
            "// import 'package:fake/x.dart';".to_owned(),
            "import 'relative.dart';".to_owned(),
        ];
        let masked = vec![
            "   import '        /x.dart';  ".to_owned(),
            "import 'relative.dart';".to_owned(),
        ];
        assert!(dart_imports(&lines, &masked).unwrap().is_empty());
    }
}
