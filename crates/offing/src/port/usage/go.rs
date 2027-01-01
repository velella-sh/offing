//! Port of `src/usage/go.ts`.

use tree_sitter::Node;

use crate::port::required::CoreResult;
use crate::port::usage::guard_symbols::{
    GuardImport, GuardImportKind, GuardLanguage, GuardPosition, GuardSymbols,
    analyze_guard_language, dotted_name, node_text,
};
use crate::port::usage::imports::go_package_name;

fn slice_quotes(literal: &str) -> String {
    let units: Vec<u16> = literal.encode_utf16().collect();
    if units.len() <= 2 {
        return String::new();
    }
    String::from_utf16_lossy(&units[1..units.len() - 1])
}

pub fn go_import(node: Node<'_>) -> Option<GuardImport> {
    let path_node = node.child_by_field_name("path")?;
    let literal = node_text(path_node)?;
    if literal.is_empty() {
        return None;
    }
    let module = slice_quotes(&literal);
    let alias = match node.child_by_field_name("name") {
        Some(name_node) => node_text(name_node).unwrap_or_default(),
        None => go_package_name(&module),
    };
    if alias == "." {
        return Some(GuardImport {
            module,
            kind: GuardImportKind::Dot,
            alias: None,
            global: None,
            position: GuardPosition::default(),
        });
    }
    if alias == "_" {
        return Some(GuardImport {
            module,
            kind: GuardImportKind::Blank,
            alias: None,
            global: None,
            position: GuardPosition::default(),
        });
    }
    Some(GuardImport {
        module,
        kind: GuardImportKind::Alias,
        alias: Some(alias),
        global: None,
        position: GuardPosition::default(),
    })
}

fn go_call(node: Node<'_>) -> Option<String> {
    dotted_name(node.child_by_field_name("function"), 0)
}

/// Reads Go import declarations and qualified or unqualified call names from one snippet.
pub fn analyze_go_guard(source: &str) -> CoreResult<Option<GuardSymbols>> {
    analyze_guard_language(GuardLanguage::Go, source, go_import, go_call)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::port::usage::guard_symbols::{GuardInvocationKind, GuardLanguage};

    #[test]
    fn recognizes_imports_and_calls() {
        let source = r#"package main
import (
  "fmt"
  alias "net/http"
  _ "database/sql"
)
func main() {
  fmt.Println("hi")
  alias.Get("x")
}
"#;
        let symbols = analyze_go_guard(source).unwrap().unwrap();
        assert_eq!(symbols.imports.len(), 3);
        assert_eq!(symbols.imports[0].module, "fmt");
        assert_eq!(symbols.imports[0].kind, GuardImportKind::Alias);
        assert_eq!(symbols.imports[1].kind, GuardImportKind::Alias);
        assert_eq!(symbols.imports[1].alias.as_deref(), Some("alias"));
        assert_eq!(symbols.imports[2].kind, GuardImportKind::Blank);
        assert_eq!(symbols.invocations.len(), 2);
        assert_eq!(symbols.invocations[0].name, "fmt.Println");
        assert_eq!(
            symbols.invocations[0].candidates,
            vec!["fmt.Println".to_owned()]
        );
        assert_eq!(symbols.invocations[0].position.line, 8.0);
        assert_eq!(symbols.invocations[0].position.column, 3.0);
        assert_eq!(
            symbols.invocations[1].candidates,
            vec!["net/http.Get".to_owned()]
        );
        let _ = (GuardInvocationKind::Call, GuardLanguage::Go);
    }
}
