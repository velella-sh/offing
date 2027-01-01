//! Port of `src/usage/java.ts`.

use tree_sitter::Node;

use crate::port::required::CoreResult;
use crate::port::usage::guard_symbols::{
    GuardImport, GuardImportKind, GuardLanguage, GuardPosition, GuardSymbols,
    analyze_guard_language, dotted_name,
};

pub fn java_import(node: Node<'_>) -> Option<GuardImport> {
    let module = dotted_name(node.named_child(0), 0)?;
    if module.is_empty() {
        return None;
    }
    let is_static = {
        let mut cursor = node.walk();
        node.children(&mut cursor)
            .any(|child| child.kind() == "static")
    };
    let has_asterisk = {
        let mut cursor = node.walk();
        node.named_children(&mut cursor)
            .any(|child| child.kind() == "asterisk")
    };
    if has_asterisk {
        return Some(GuardImport {
            module,
            kind: if is_static {
                GuardImportKind::StaticWildcard
            } else {
                GuardImportKind::Namespace
            },
            alias: None,
            global: None,
            position: GuardPosition::default(),
        });
    }
    let alias = match module.rsplit_once('.') {
        Some((_, last)) => last.to_owned(),
        None => module.clone(),
    };
    Some(GuardImport {
        module,
        kind: if is_static {
            GuardImportKind::Static
        } else {
            GuardImportKind::Type
        },
        alias: Some(alias),
        global: None,
        position: GuardPosition::default(),
    })
}

pub fn java_call(node: Node<'_>) -> Option<String> {
    if node.kind() == "object_creation_expression" {
        return dotted_name(node.child_by_field_name("type"), 0);
    }
    let receiver = node.child_by_field_name("object");
    let name = dotted_name(node.child_by_field_name("name"), 0);
    let Some(receiver) = receiver else {
        return name;
    };
    let qualified = dotted_name(Some(receiver), 0);
    match (qualified, name) {
        (Some(qualified), Some(name)) if !qualified.is_empty() && !name.is_empty() => {
            Some(format!("{qualified}.{name}"))
        }
        _ => None,
    }
}

/// Reads Java imports, method calls and constructor calls from one snippet.
pub fn analyze_java_guard(source: &str) -> CoreResult<Option<GuardSymbols>> {
    analyze_guard_language(GuardLanguage::Java, source, java_import, java_call)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_java_imports_and_calls() {
        let source = r#"import java.util.List;
import static org.junit.Assert.assertEquals;
import com.example.*;
class A {
  void f() {
    List<String> xs = new java.util.ArrayList<>();
    org.junit.Assert.assertEquals(1, 2);
  }
}
"#;
        let symbols = analyze_java_guard(source).unwrap().unwrap();
        assert_eq!(symbols.imports.len(), 3);
        assert_eq!(symbols.imports[0].kind, GuardImportKind::Type);
        assert_eq!(symbols.imports[0].alias.as_deref(), Some("List"));
        assert_eq!(symbols.imports[1].kind, GuardImportKind::Static);
        assert_eq!(symbols.imports[2].kind, GuardImportKind::Namespace);
        assert!(symbols.invocations.iter().any(|item| item.kind
            == crate::port::usage::guard_symbols::GuardInvocationKind::Construct
            && item.name == "java.util.ArrayList"));
    }
}
