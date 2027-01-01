//! Port of `src/usage/javascript-imports.ts`.

use std::sync::LazyLock;

use fancy_regex::Regex;

use crate::port::required::CoreResult;
use crate::port::usage::imports::{Binding, ImportReference, javascript_bindings};
use crate::port::usage::support::{find_utf16, regex};

static DESTRUCTURED_ENTRY: LazyLock<Regex> = LazyLock::new(|| {
    regex(r"^\s*([A-Za-z_$][A-Za-z0-9_$]*)(?:\s*:\s*([A-Za-z_$][A-Za-z0-9_$]*))?\s*$")
        .expect("valid destructured binding regex")
});

static IMPORT_FORMS: LazyLock<Vec<Regex>> = LazyLock::new(|| {
    vec![
        regex(r#"(?<![A-Za-z0-9_])import\s+(.+?)\s+from\s+["']([^"']+)["']"#)
            .expect("valid import from regex"),
        regex(r#"(?<![A-Za-z0-9_])import\s+["']([^"']+)["']"#)
            .expect("valid bare import regex"),
        regex(
            r#"(?<![A-Za-z0-9_])(?:const|let|var)\s+([A-Za-z_$][A-Za-z0-9_$]*)\s*=\s*require\(\s*["']([^"']+)["']\s*\)"#,
        )
        .expect("valid require binding regex"),
        regex(
            r#"(?<![A-Za-z0-9_])(?:const|let|var)\s+\{([^}]+)\}\s*=\s*require\(\s*["']([^"']+)["']\s*\)"#,
        )
        .expect("valid destructured require regex"),
        regex(r#"(?<![A-Za-z0-9_])import\(\s*["']([^"']+)["']\s*\)"#)
            .expect("valid dynamic import regex"),
    ]
});

/// `const { get: fetch } = require("request")` binds `fetch` to `get`; an unaliased name binds itself.
pub fn destructured_require_bindings(names: &str, module: &str) -> Vec<Binding> {
    let mut bindings = Vec::new();
    for one in names.split(',') {
        let Some(captured) = DESTRUCTURED_ENTRY.captures(one).ok().flatten() else {
            continue;
        };
        let Some(imported) = captured.get(1) else {
            continue;
        };
        let imported = imported.as_str().to_owned();
        let local = captured
            .get(2)
            .map(|value| value.as_str())
            .unwrap_or(&imported)
            .to_owned();
        bindings.push(Binding {
            module: module.to_owned(),
            local,
            imported,
        });
    }
    bindings
}

fn read_form(
    form: usize,
    captured: &fancy_regex::Captures<'_>,
) -> CoreResult<Option<(String, Vec<Binding>)>> {
    match form {
        0 => {
            let (Some(clause), Some(module)) = (captured.get(1), captured.get(2)) else {
                return Ok(None);
            };
            let module = module.as_str().to_owned();
            let bindings = javascript_bindings(clause.as_str(), &module)?;
            Ok(Some((module, bindings)))
        }
        1 | 4 => {
            let Some(module) = captured.get(1) else {
                return Ok(None);
            };
            Ok(Some((module.as_str().to_owned(), Vec::new())))
        }
        2 => {
            let (Some(local), Some(module)) = (captured.get(1), captured.get(2)) else {
                return Ok(None);
            };
            let module = module.as_str().to_owned();
            Ok(Some((
                module.clone(),
                vec![Binding {
                    module,
                    local: local.as_str().to_owned(),
                    imported: "*".to_owned(),
                }],
            )))
        }
        3 => {
            let (Some(names), Some(module)) = (captured.get(1), captured.get(2)) else {
                return Ok(None);
            };
            let module = module.as_str().to_owned();
            let bindings = destructured_require_bindings(names.as_str(), &module);
            Ok(Some((module, bindings)))
        }
        _ => Ok(None),
    }
}

/// Every module name the regex fallback reads from one line, with its bindings.
pub fn javascript_imports(line: &str, line_number: f64) -> CoreResult<Vec<ImportReference>> {
    let mut references = Vec::new();
    for (form, pattern) in IMPORT_FORMS.iter().enumerate() {
        for captured in pattern.captures_iter(line) {
            let captured = captured.map_err(|error| {
                crate::port::required::JsError::syntax_error(format!("invalid regex: {error}"))
            })?;
            let Some(whole) = captured.get(0) else {
                continue;
            };
            let Some((module, bindings)) = read_form(form, &captured)? else {
                continue;
            };
            let column = find_utf16(line, &module, whole.start())
                .map(|value| value as f64)
                .unwrap_or(0.0);
            references.push(ImportReference {
                module,
                line: line_number,
                column,
                bindings,
            });
        }
    }
    Ok(references)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_all_five_forms_in_order_with_utf16_columns() {
        let line =
            "const x = require('a'); const {get: fetch} = require('b'); import 'c'; import('d');";
        let imports = javascript_imports(&format!("é {line}"), 2.0).unwrap();
        assert_eq!(imports.len(), 4);
        assert_eq!(imports[0].module, "c");
        assert_eq!(imports[0].column, 70.0);
        assert_eq!(imports[1].module, "a");
        assert_eq!(imports[1].column, 22.0);
        assert_eq!(imports[2].module, "b");
        assert_eq!(imports[2].column, 57.0);
        assert_eq!(imports[2].bindings[0].local, "fetch");
        assert_eq!(imports[2].bindings[0].imported, "get");
        assert_eq!(imports[3].module, "d");
        assert_eq!(imports[3].column, 82.0);
        assert_eq!(imports[3].line, 2.0);
    }

    #[test]
    fn handles_import_from_and_unaliased_destructuring() {
        let imports = javascript_imports("import fs, {read as r} from 'node:fs';", 1.0).unwrap();
        assert_eq!(imports.len(), 1);
        assert_eq!(imports[0].module, "node:fs");
        assert_eq!(imports[0].column, 30.0);
        assert_eq!(imports[0].bindings.len(), 2);
        let bindings = destructured_require_bindings("a, b: c, bad-name", "m");
        assert_eq!(bindings.len(), 2);
        assert_eq!(bindings[1].local, "c");
    }
}
