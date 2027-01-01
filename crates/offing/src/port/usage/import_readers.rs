//! Port of `src/usage/import-readers.ts`.

use std::sync::LazyLock;

use fancy_regex::Regex;

use crate::port::required::CoreResult;
use crate::port::usage::dart::dart_imports;
use crate::port::usage::imports::{
    ImportReference, csharp_imports, go_imports, jvm_imports, python_imports, swift_imports,
};
use crate::port::usage::javascript_imports::javascript_imports;
use crate::port::usage::php::{PhpUseScan, php_imports_from_requires};
use crate::port::usage::ruby::ruby_imports;
use crate::port::usage::rust::rust_imports;
use crate::port::usage::support::regex;
use crate::types::SourceLanguage;

static JAVASCRIPT_HINT: LazyLock<Regex> = LazyLock::new(|| {
    regex(r"(?<![A-Za-z0-9_])(?:import|require)(?![A-Za-z0-9_])")
        .expect("valid javascript import hint")
});

static PYTHON_HINT: LazyLock<Regex> = LazyLock::new(|| {
    regex(r"(?<![A-Za-z0-9_])(?:from|import)(?![A-Za-z0-9_])").expect("valid python import hint")
});

fn read_imports_per_line(
    hint: &Regex,
    read: impl Fn(&str, f64) -> CoreResult<Vec<ImportReference>>,
    lines: &[String],
    masked_lines: &[String],
) -> CoreResult<Vec<ImportReference>> {
    let mut references = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let masked = masked_lines.get(index).map(String::as_str).unwrap_or("");
        if !hint.is_match(masked).unwrap_or(false) {
            continue;
        }
        references.extend(read(line, (index + 1) as f64)?);
    }
    Ok(references)
}

/// Every module name the file binds, in the order its lines mention them.
pub fn file_imports(
    language: &SourceLanguage,
    lines: &[String],
    masked_lines: &[String],
    uses: Option<&PhpUseScan>,
) -> CoreResult<Vec<ImportReference>> {
    if *language == SourceLanguage::Php
        && let Some(uses) = uses
    {
        let mut references = php_imports_from_requires(lines, masked_lines)?;
        for hit in &uses.imports {
            references.push(ImportReference {
                module: hit.module.clone(),
                line: hit.line,
                column: hit.column,
                bindings: Vec::new(),
            });
        }
        return Ok(references);
    }
    match language {
        SourceLanguage::Javascript | SourceLanguage::Typescript => {
            read_imports_per_line(&JAVASCRIPT_HINT, javascript_imports, lines, masked_lines)
        }
        SourceLanguage::Python => {
            read_imports_per_line(&PYTHON_HINT, python_imports, lines, masked_lines)
        }
        SourceLanguage::Ruby => ruby_imports(lines, masked_lines),
        SourceLanguage::Go => go_imports(lines, masked_lines),
        SourceLanguage::Rust => rust_imports(lines, masked_lines),
        SourceLanguage::Csharp => csharp_imports(lines, masked_lines),
        SourceLanguage::Java | SourceLanguage::Kotlin => jvm_imports(lines, masked_lines),
        SourceLanguage::Swift => swift_imports(lines, masked_lines),
        SourceLanguage::Dart => dart_imports(lines, masked_lines),
        _ => Ok(Vec::new()),
    }
}
