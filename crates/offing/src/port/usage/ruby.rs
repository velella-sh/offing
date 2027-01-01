//! Port of `src/usage/ruby.ts`.

use std::collections::{HashMap, HashSet};

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

use crate::port::required::CoreResult;
use crate::port::usage::imports::ImportReference;
use crate::port::usage::ruby_invocations::{RubyArgument, RubyKind, ruby_invocations};
use crate::port::usage::support::regex;

const RUBY_MAX_ALIASES: usize = 256;
const RUBY_MAX_ALIAS_DEPTH: usize = 8;
const RUBY_MAX_RECEIVER_FORMS: usize = 64;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RubyAlias {
    pub local: String,
    pub target: String,
}

/// Resolve `name` through constant assignments iteratively.
pub fn resolve_ruby_alias(
    name: &str,
    assigned: &IndexMap<String, String>,
    memo: &mut HashMap<String, Option<String>>,
) -> Option<String> {
    if let Some(cached) = memo.get(name) {
        return cached.clone();
    }
    let mut current = name.to_owned();
    let mut suffix = String::new();
    let mut seen: HashSet<String> = HashSet::new();
    for _ in 0..RUBY_MAX_ALIAS_DEPTH {
        if seen.contains(&current) {
            memo.insert(name.to_owned(), None);
            return None;
        }
        seen.insert(current.clone());
        let next = assigned.get(&current).filter(|value| !value.is_empty());
        let Some(next) = next else {
            let resolved = format!("{current}{suffix}");
            memo.insert(name.to_owned(), Some(resolved.clone()));
            return Some(resolved);
        };
        let parts: Vec<&str> = next.split("::").collect();
        if parts.len() > 1 {
            suffix = format!("::{}{}", parts[1..].join("::"), suffix);
        }
        current = parts.first().copied().unwrap_or("").to_owned();
    }
    memo.insert(name.to_owned(), None);
    None
}

/// `Parser = JSON` and `parser = ::JSON::Parser`, including an alias of an alias in the same file.
pub fn ruby_aliases(masked_lines: &[String]) -> CoreResult<Vec<RubyAlias>> {
    let assigned_pattern = regex(
        r"^\s*([$@]{0,2}[A-Za-z_][A-Za-z0-9_]*)\s*(?:\|\|)?=\s*(?:::)?([A-Z][A-Za-z0-9_]*(?:::[A-Z][A-Za-z0-9_]*)*)\s*$",
    )?;
    let mut assigned: IndexMap<String, String> = IndexMap::new();
    for line in masked_lines {
        if assigned.len() >= RUBY_MAX_ALIASES {
            break;
        }
        let Some(captured) = assigned_pattern.captures(line).ok().flatten() else {
            continue;
        };
        let (Some(local), Some(target)) = (captured.get(1), captured.get(2)) else {
            continue;
        };
        if local.as_str().is_empty() || target.as_str().is_empty() {
            continue;
        }
        assigned.insert(local.as_str().to_owned(), target.as_str().to_owned());
    }
    let mut memo: HashMap<String, Option<String>> = HashMap::new();
    let mut aliases = Vec::new();
    let keys: Vec<String> = assigned.keys().cloned().collect();
    for local in keys {
        let target = resolve_ruby_alias(&local, &assigned, &mut memo);
        if let Some(target) = target
            && target != local
        {
            aliases.push(RubyAlias { local, target });
        }
    }
    Ok(aliases)
}

/// Qualified call forms for a target such as `JSON.parse`, plus receivers assigned from that constant.
pub fn ruby_receivers(target: &str, aliases: &[RubyAlias]) -> Vec<Vec<String>> {
    let normalized = target.replace("::", ".");
    let parts: Vec<String> = normalized
        .split('.')
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .collect();
    if parts.len() < 2 {
        return Vec::new();
    }
    let mut forms = vec![parts.clone()];
    let mut seen: HashSet<String> = HashSet::new();
    seen.insert(parts.join("\0"));
    for alias in aliases {
        if forms.len() >= RUBY_MAX_RECEIVER_FORMS {
            break;
        }
        let alias_parts: Vec<&str> = alias.target.split("::").collect();
        if alias_parts.is_empty() || alias_parts.len() >= parts.len() {
            continue;
        }
        if !alias_parts
            .iter()
            .enumerate()
            .all(|(index, part)| *part == parts[index])
        {
            continue;
        }
        let mut form = vec![alias.local.clone()];
        form.extend_from_slice(&parts[alias_parts.len()..]);
        let key = form.join("\0");
        if seen.contains(&key) {
            continue;
        }
        seen.insert(key);
        forms.push(form);
    }
    forms
}

/// `require`/`load`/`gem`/`autoload` of a string. `require_relative` is a local file, not a gem.
pub fn ruby_imports(lines: &[String], masked_lines: &[String]) -> CoreResult<Vec<ImportReference>> {
    let mut references = Vec::new();
    for invocation in ruby_invocations(lines, masked_lines)?.invocations {
        let RubyArgument::Literal { value, column } = invocation.argument else {
            continue;
        };
        if invocation.kind == RubyKind::RequireRelative {
            continue;
        }
        let module = value.strip_suffix(".rb").unwrap_or(&value);
        if module.is_empty() {
            continue;
        }
        references.push(ImportReference {
            module: module.to_owned(),
            line: invocation.line,
            column,
            bindings: Vec::new(),
        });
    }
    Ok(references)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_alias_chains_and_cycles() {
        let aliases = ruby_aliases(&[
            "Parser = JSON".to_owned(),
            "MyParser = Parser".to_owned(),
            "A = B".to_owned(),
            "B = A".to_owned(),
        ])
        .unwrap();
        assert!(aliases.contains(&RubyAlias {
            local: "Parser".to_owned(),
            target: "JSON".to_owned()
        }));
        assert!(aliases.contains(&RubyAlias {
            local: "MyParser".to_owned(),
            target: "JSON".to_owned()
        }));
        assert!(
            !aliases
                .iter()
                .any(|alias| alias.local == "A" || alias.local == "B")
        );
        let receivers = ruby_receivers("JSON::Parser", &aliases);
        assert_eq!(receivers[0], vec!["JSON", "Parser"]);
        assert!(receivers.contains(&vec!["Parser".to_owned(), "Parser".to_owned()]));
        assert!(receivers.contains(&vec!["MyParser".to_owned(), "Parser".to_owned()]));
    }
}
