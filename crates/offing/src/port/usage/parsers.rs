//! Port of `src/usage/parsers.ts`.

use crate::port::required::CoreResult;
use crate::port::source_files::language_for;
use crate::port::usage::csharp::analyze_csharp_guard;
use crate::port::usage::file_scan::SourceFile;
use crate::port::usage::go::analyze_go_guard;
use crate::port::usage::guard_symbols::GuardSymbols;
use crate::port::usage::java::analyze_java_guard;
use crate::port::usage::javascript::analyze_javascript_file;
use crate::port::usage::python::analyze_python_source;
use crate::port::usage::usage_results::ParsedUsages;
use crate::types::{SourceLanguage, SourceUsageContract};

/// The usages of one file from the parser that covers its language.
pub fn parsed_usages(
    file: &SourceFile,
    contents: &str,
    contracts: &[SourceUsageContract],
) -> CoreResult<Option<ParsedUsages>> {
    let result = match file.language {
        SourceLanguage::Python => analyze_python_source(&file.path, contents, contracts),
        SourceLanguage::Javascript | SourceLanguage::Typescript => {
            analyze_javascript_file(&file.path, file.language, contents, contracts)
        }
        _ => return Ok(None),
    };
    // The baseline catches a failed parser and lets the regex scanner read the file.
    Ok(result.ok().flatten())
}

/// Routes snippets to their lazily loaded Go, Java or C# syntax frontend.
pub fn analyze_guard_symbols(path: &str, source: &str) -> CoreResult<Option<GuardSymbols>> {
    match language_for(path)? {
        Some(SourceLanguage::Go) => analyze_go_guard(source),
        Some(SourceLanguage::Java) => analyze_java_guard(source),
        Some(SourceLanguage::Csharp) => analyze_csharp_guard(source),
        _ => Ok(None),
    }
}
