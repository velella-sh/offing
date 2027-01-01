//! Port of `src/usage/imports.ts`.

use serde::{Deserialize, Serialize};

use crate::port::required::CoreResult;
use crate::port::usage::support::{find_utf16, is_js_whitespace, regex, trim, utf16_index};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Binding {
    pub module: String,
    pub local: String,
    pub imported: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImportReference {
    pub module: String,
    pub line: f64,
    pub column: f64,
    pub bindings: Vec<Binding>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SwiftAlias {
    pub local: String,
    pub target: String,
}

fn column_of(line: &str, needle: &str) -> f64 {
    find_utf16(line, needle, 0).unwrap_or(0) as f64
}

fn first_non_space_column(line: &str) -> f64 {
    let byte = line
        .char_indices()
        .find(|(_, character)| !is_js_whitespace(*character))
        .map(|(byte, _)| byte);
    match byte {
        Some(byte) => utf16_index(line, byte) as f64 + 1.0,
        None => 0.0,
    }
}

fn line_at(lines: &[String], index: usize) -> String {
    lines.get(index).cloned().unwrap_or_default()
}

pub fn javascript_bindings(clause: &str, module: &str) -> CoreResult<Vec<Binding>> {
    let mut bindings = Vec::new();
    let namespace_pattern = regex(r"\*\s+as\s+([A-Za-z_$][A-Za-z0-9_$]*)")?;
    if let Some(captures) = namespace_pattern.captures(clause).ok().flatten()
        && let Some(namespace) = captures.get(1)
    {
        bindings.push(Binding {
            module: module.to_owned(),
            local: namespace.as_str().to_owned(),
            imported: "*".to_owned(),
        });
    }

    let named_pattern = regex(r"\{([^}]+)\}")?;
    if let Some(captures) = named_pattern.captures(clause).ok().flatten()
        && let Some(named) = captures.get(1)
    {
        let entry_pattern =
            regex(r"^\s*([A-Za-z_$][A-Za-z0-9_$]*)(?:\s+as\s+([A-Za-z_$][A-Za-z0-9_$]*))?\s*$")?;
        for entry in named.as_str().split(',') {
            if let Some(entry) = entry_pattern.captures(entry).ok().flatten()
                && let Some(imported) = entry.get(1)
            {
                let local = entry
                    .get(2)
                    .map(|value| value.as_str())
                    .unwrap_or(imported.as_str());
                bindings.push(Binding {
                    module: module.to_owned(),
                    imported: imported.as_str().to_owned(),
                    local: local.to_owned(),
                });
            }
        }
    }

    let default_binding = trim(clause.split(',').next().unwrap_or(""));
    let identifier = regex(r"^[A-Za-z_$][A-Za-z0-9_$]*$")?;
    if !default_binding.is_empty() && identifier.is_match(default_binding).unwrap_or(false) {
        bindings.push(Binding {
            module: module.to_owned(),
            local: default_binding.to_owned(),
            imported: "default".to_owned(),
        });
    }
    Ok(bindings)
}

pub fn python_imports(line: &str, line_number: f64) -> CoreResult<Vec<ImportReference>> {
    let mut references = Vec::new();
    let direct =
        regex(r"^\s*import\s+([A-Za-z_][A-Za-z0-9_.]*)(?:\s+as\s+([A-Za-z_][A-Za-z0-9_]*))?")?;
    if let Some(captures) = direct.captures(line).ok().flatten()
        && let Some(module_match) = captures.get(1)
    {
        let module = module_match.as_str().to_owned();
        let local = captures
            .get(2)
            .map(|value| value.as_str().to_owned())
            .unwrap_or_else(|| module.split('.').next().unwrap_or(&module).to_owned());
        references.push(ImportReference {
            module: module.clone(),
            line: line_number,
            column: column_of(line, &module),
            bindings: vec![Binding {
                module,
                local,
                imported: "*".to_owned(),
            }],
        });
    }

    let from = regex(r"^\s*from\s+([A-Za-z_][A-Za-z0-9_.]*)\s+import\s+(.+)$")?;
    if let Some(captures) = from.captures(line).ok().flatten()
        && let (Some(module_match), Some(names_match)) = (captures.get(1), captures.get(2))
    {
        let module = module_match.as_str().to_owned();
        let binding_pattern =
            regex(r"^\s*([A-Za-z_][A-Za-z0-9_]*)(?:\s+as\s+([A-Za-z_][A-Za-z0-9_]*))?\s*$")?;
        let mut bindings = Vec::new();
        for entry in names_match.as_str().split(',') {
            if let Some(binding) = binding_pattern.captures(entry).ok().flatten()
                && let Some(imported) = binding.get(1)
            {
                bindings.push(Binding {
                    module: module.clone(),
                    imported: imported.as_str().to_owned(),
                    local: binding
                        .get(2)
                        .map(|value| value.as_str())
                        .unwrap_or(imported.as_str())
                        .to_owned(),
                });
            }
        }
        references.push(ImportReference {
            module: module.clone(),
            line: line_number,
            column: column_of(line, &module),
            bindings,
        });
    }
    Ok(references)
}

/// Swift module imports, including declaration-specific and underscored attribute forms.
pub fn swift_imports(
    lines: &[String],
    masked_lines: &[String],
) -> CoreResult<Vec<ImportReference>> {
    let mut references = Vec::new();
    let entry = regex(
        r"^\s*(?:(?:@testable|@_exported|@_implementationOnly|@preconcurrency)\s+)?import\s+(?:(?:typealias|struct|class|enum|protocol|let|var|func)\s+)?([A-Za-z_][A-Za-z0-9_]*)",
    )?;
    for (index, masked) in masked_lines.iter().enumerate() {
        let Some(captures) = entry.captures(masked).ok().flatten() else {
            continue;
        };
        let Some(module) = captures.get(1) else {
            continue;
        };
        let module = module.as_str().to_owned();
        let line = line_at(lines, index);
        references.push(ImportReference {
            column: column_of(&line, &module),
            line: (index + 1) as f64,
            bindings: vec![Binding {
                module: module.clone(),
                local: module.clone(),
                imported: "*".to_owned(),
            }],
            module,
        });
    }
    Ok(references)
}

/// Simple source-level aliases such as `typealias LegacyClient = OldSDK.Client`.
pub fn swift_aliases(masked_lines: &[String]) -> CoreResult<Vec<SwiftAlias>> {
    let mut aliases = Vec::new();
    let entry = regex(
        r"^\s*(?:public\s+|internal\s+|private\s+|fileprivate\s+)?typealias\s+([A-Za-z_][A-Za-z0-9_]*)\s*=\s*([A-Za-z_][A-Za-z0-9_]*(?:\s*\.\s*[A-Za-z_][A-Za-z0-9_]*)*)",
    )?;
    for line in masked_lines {
        let Some(captures) = entry.captures(line).ok().flatten() else {
            continue;
        };
        let (Some(local), Some(target)) = (captures.get(1), captures.get(2)) else {
            continue;
        };
        let cleaned: String = target
            .as_str()
            .chars()
            .filter(|character| !is_js_whitespace(*character))
            .collect();
        aliases.push(SwiftAlias {
            local: local.as_str().to_owned(),
            target: cleaned,
        });
    }
    Ok(aliases)
}

/// `using` directives in a C# file.
pub fn csharp_imports(
    lines: &[String],
    masked_lines: &[String],
) -> CoreResult<Vec<ImportReference>> {
    let mut references = Vec::new();
    let entry = regex(
        r"^\s*(?:global\s+)?using\s+(static\s+)?(?:([A-Za-z_][A-Za-z0-9_]*)\s*=\s*)?([A-Za-z_][A-Za-z0-9_.]*)\s*;",
    )?;
    for (index, masked) in masked_lines.iter().enumerate() {
        let Some(captures) = entry.captures(masked).ok().flatten() else {
            continue;
        };
        let Some(module_match) = captures.get(3) else {
            continue;
        };
        let module = module_match.as_str().to_owned();
        let line = line_at(lines, index);
        let alias = captures.get(2).map(|value| value.as_str());
        let is_static = captures.get(1).is_some();
        let bindings = match alias {
            Some(local) if !is_static => vec![Binding {
                module: module.clone(),
                local: local.to_owned(),
                imported: "*".to_owned(),
            }],
            _ => Vec::new(),
        };
        references.push(ImportReference {
            module,
            line: (index + 1) as f64,
            column: first_non_space_column(&line),
            bindings,
        });
    }
    Ok(references)
}

/// The identifier a Go import path binds by default.
pub fn go_package_name(path: &str) -> String {
    let parts: Vec<&str> = path.split('/').collect();
    let mut name = parts.last().copied().unwrap_or("");
    if parts.len() > 1 && is_version_major(name) {
        name = parts[parts.len() - 2];
    }
    let name = name.strip_prefix("go-").unwrap_or(name);
    let name = name
        .strip_suffix(".go")
        .or_else(|| name.strip_suffix("-go"))
        .unwrap_or(name);
    name.chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '_' {
                character
            } else {
                '_'
            }
        })
        .collect()
}

fn is_version_major(name: &str) -> bool {
    let Some(rest) = name.strip_prefix('v') else {
        return false;
    };
    !rest.is_empty() && rest.chars().all(|character| character.is_ascii_digit())
}

/// Import declarations in a Go file: single lines and `import ( ... )` groups.
pub fn go_imports(lines: &[String], masked_lines: &[String]) -> CoreResult<Vec<ImportReference>> {
    let mut references = Vec::new();
    let mut in_group = false;
    let entry = regex(r#"^\s*(?:import\s+)?(?:([A-Za-z_][A-Za-z0-9_]*|\.)\s+)?"([^"]+)""#)?;
    let group_open = regex(r"^\s*import\s*\(")?;
    let group_close = regex(r"^\s*\)")?;
    let group_end = regex(r"\)\s*$")?;
    let single = regex(r#"^\s*import\s+(?:[A-Za-z_][A-Za-z0-9_]*\s+|\.\s+)?""#)?;
    let import_word = regex(r"^\s*import(?![A-Za-z0-9_])")?;
    for (index, masked) in masked_lines.iter().enumerate() {
        let line = line_at(lines, index);
        let candidate = if in_group {
            if group_close.is_match(masked).unwrap_or(false) {
                in_group = false;
                continue;
            }
            Some(line.clone())
        } else if group_open.is_match(masked).unwrap_or(false) {
            in_group = !group_end.is_match(masked).unwrap_or(false);
            continue;
        } else if single.is_match(&line).unwrap_or(false)
            && import_word.is_match(masked).unwrap_or(false)
        {
            Some(line.clone())
        } else {
            None
        };
        let Some(candidate) = candidate else {
            continue;
        };
        let Some(captures) = entry.captures(&candidate).ok().flatten() else {
            continue;
        };
        let Some(module_match) = captures.get(2) else {
            continue;
        };
        let module = module_match.as_str().to_owned();
        let alias = captures.get(1).map(|value| value.as_str());
        let bindings = if matches!(alias, Some("_" | ".")) {
            Vec::new()
        } else {
            vec![Binding {
                module: module.clone(),
                local: alias
                    .map(str::to_owned)
                    .unwrap_or_else(|| go_package_name(&module)),
                imported: "*".to_owned(),
            }]
        };
        references.push(ImportReference {
            column: column_of(&line, &module),
            module: module.clone(),
            line: (index + 1) as f64,
            bindings,
        });
    }
    Ok(references)
}

/// Import declarations in a Java or Kotlin file.
pub fn jvm_imports(lines: &[String], masked_lines: &[String]) -> CoreResult<Vec<ImportReference>> {
    let mut references = Vec::new();
    let import_word = regex(r"^\s*import\s")?;
    let entry = regex(
        r"^\s*import\s+(?:static\s+)?([A-Za-z_][A-Za-z0-9_$]*(?:\.[A-Za-z_][A-Za-z0-9_$]*)*)(?:\.\*)?",
    )?;
    for (index, masked) in masked_lines.iter().enumerate() {
        if !import_word.is_match(masked).unwrap_or(false) {
            continue;
        }
        let line = line_at(lines, index);
        let Some(captures) = entry.captures(&line).ok().flatten() else {
            continue;
        };
        let Some(module) = captures.get(1) else {
            continue;
        };
        let module = module.as_str().to_owned();
        references.push(ImportReference {
            column: column_of(&line, &module),
            module,
            line: (index + 1) as f64,
            bindings: Vec::new(),
        });
    }
    Ok(references)
}
