//! Port of `src/usage/csharp.ts`.

use tree_sitter::Node;

use crate::port::required::CoreResult;
use crate::port::usage::guard_symbols::{
    GuardImport, GuardImportKind, GuardLanguage, GuardPosition, GuardSymbols,
    analyze_guard_language, dotted_name,
};

pub fn csharp_import(node: Node<'_>) -> Option<GuardImport> {
    let count = node.named_child_count();
    let last = count
        .checked_sub(1)
        .and_then(|index| node.named_child(index as u32));
    let module = dotted_name(last, 0)?;
    if module.is_empty() {
        return None;
    }
    let (global, is_static) = {
        let mut cursor = node.walk();
        let mut global = false;
        let mut is_static = false;
        for child in node.children(&mut cursor) {
            match child.kind() {
                "global" => global = true,
                "static" => is_static = true,
                _ => {}
            }
        }
        (global, is_static)
    };
    let alias = dotted_name(node.child_by_field_name("name"), 0);
    let alias_truthy = alias.as_deref().is_some_and(|value| !value.is_empty());
    let module = module
        .strip_prefix("global::")
        .unwrap_or(&module)
        .to_owned();
    Some(GuardImport {
        module,
        kind: if alias_truthy {
            GuardImportKind::Alias
        } else if is_static {
            GuardImportKind::StaticWildcard
        } else {
            GuardImportKind::Namespace
        },
        alias: if alias_truthy { alias } else { None },
        global: if global { Some(true) } else { None },
        position: GuardPosition::default(),
    })
}

pub fn csharp_call(node: Node<'_>) -> Option<String> {
    let field = if node.kind() == "object_creation_expression" {
        "type"
    } else {
        "function"
    };
    let target = node.child_by_field_name(field);
    if let Some(target) = target
        && target.kind() == "member_access_expression"
    {
        let receiver = target.child_by_field_name("expression");
        if let Some(receiver) = receiver
            && receiver.kind() == "object_creation_expression"
        {
            let type_name = dotted_name(receiver.child_by_field_name("type"), 0);
            let member = dotted_name(target.child_by_field_name("name"), 0);
            return match (type_name, member) {
                (Some(type_name), Some(member)) if !type_name.is_empty() && !member.is_empty() => {
                    Some(format!("{type_name}.{member}"))
                }
                _ => None,
            };
        }
    }
    dotted_name(target, 0)
}

/// Reads C# using directives, member calls and constructions from one snippet.
pub fn analyze_csharp_guard(source: &str) -> CoreResult<Option<GuardSymbols>> {
    analyze_guard_language(GuardLanguage::Csharp, source, csharp_import, csharp_call)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_csharp_imports_and_calls() {
        let source = r#"using System;
using Alias = System.Text.StringBuilder;
global using static Helpers;
class A {
  void F() {
    var text = new System.Text.StringBuilder().Append("x");
  }
}
"#;
        let symbols = analyze_csharp_guard(source).unwrap().unwrap();
        assert_eq!(symbols.imports.len(), 3);
        assert_eq!(symbols.imports[0].module, "System");
        assert_eq!(symbols.imports[0].kind, GuardImportKind::Namespace);
        assert_eq!(symbols.imports[1].module, "System.Text.StringBuilder");
        assert_eq!(symbols.imports[1].kind, GuardImportKind::Alias);
        assert_eq!(symbols.imports[1].alias.as_deref(), Some("Alias"));
        assert_eq!(symbols.imports[2].global, Some(true));
        assert_eq!(symbols.imports[2].kind, GuardImportKind::StaticWildcard);
        assert!(
            symbols
                .invocations
                .iter()
                .any(|item| item.name == "System.Text.StringBuilder")
        );
    }
}
