//! Port of `src/lineage/render.ts`.

use std::collections::{HashMap, HashSet};

use indexmap::IndexSet;

use crate::port::lineage::index::{ImageChain, ImageLineage, LineageLink};
use crate::port::mermaid::escape_mermaid_label;
use crate::port::required::CoreResult;

fn inline(value: &str) -> String {
    value
        .chars()
        .map(|ch| {
            if ch.is_control()
                || ('\u{202a}'..='\u{202e}').contains(&ch)
                || ('\u{2066}'..='\u{2069}').contains(&ch)
            {
                ' '
            } else {
                ch
            }
        })
        .collect()
}

fn location(repository: Option<&str>, path: &str, line: usize) -> String {
    format!(
        "{}{}:{line}",
        repository
            .map(|repository| format!("{}/", inline(repository)))
            .unwrap_or_default(),
        inline(path)
    )
}

fn link_location(link: &LineageLink) -> String {
    location(link.repository.as_deref(), &link.path, link.line)
}

fn link_label(link: &LineageLink) -> String {
    let reference = inline(&link.reference);
    let resolved = link
        .resolved_reference
        .as_deref()
        .map(|value| format!(" → {}", inline(value)))
        .unwrap_or_default();
    format!(
        "{} {reference}{resolved} ({})",
        link.relationship.to_uppercase(),
        link_location(link)
    )
}

fn details(link: &LineageLink) -> String {
    let mut status_parts: Vec<String> = vec![link.status.clone()];
    if let Some(deadline) = &link.deadline {
        status_parts.push(deadline.clone());
    }
    if let Some(reason) = &link.reason {
        status_parts.push(reason.clone());
    }
    let status = status_parts.join(", ");
    let tags = link
        .matching_tags
        .as_ref()
        .filter(|tags| !tags.is_empty())
        .map(|tags| format!("; matching tags: {}", tags.join(", ")))
        .unwrap_or_default();
    let producer = link
        .producer
        .as_ref()
        .map(|producer| {
            format!(
                "; build: {}",
                location(
                    producer.repository.as_deref(),
                    &producer.path,
                    producer.line
                )
            )
        })
        .unwrap_or_default();
    let os = match &link.base_os {
        Some(serde_json::Value::String(value)) if value == "no-data" => {
            "; base OS: no-data".to_owned()
        }
        Some(serde_json::Value::Object(object)) => {
            let family = object
                .get("family")
                .and_then(|value| value.as_str())
                .unwrap_or("");
            let version = object
                .get("version")
                .and_then(|value| value.as_str())
                .unwrap_or("");
            let codename = object
                .get("codename")
                .and_then(|value| value.as_str())
                .map(|codename| format!(" ({})", inline(codename)))
                .unwrap_or_default();
            format!(
                "; base OS: {} {}{codename}",
                inline(family),
                inline(version)
            )
        }
        _ => String::new(),
    };
    let incomplete = if link.tag_lookup_incomplete.unwrap_or(false) {
        "; tag listing incomplete"
    } else {
        ""
    };
    format!("[{status}{os}{tags}{incomplete}{producer}]")
}

/// The full evidence leading to one actionable link, including every route to a shared stage.
pub fn chain_evidence(chain: &ImageChain, target: usize) -> String {
    let mut edges: IndexSet<String> = IndexSet::new();
    let mut visited: HashSet<usize> = HashSet::new();
    fn visit(
        index: usize,
        chain: &ImageChain,
        edges: &mut IndexSet<String>,
        visited: &mut HashSet<usize>,
    ) {
        if !visited.insert(index) {
            return;
        }
        let Some(link) = chain.links.get(index) else {
            return;
        };
        if link.parents.is_empty() {
            edges.insert(format!("{} → {}", inline(&chain.image), link_label(link)));
        }
        if let Some(producer) = &link.producer {
            edges.insert(format!(
                "{} build declaration at {}",
                inline(&link.reference),
                location(
                    producer.repository.as_deref(),
                    &producer.path,
                    producer.line
                )
            ));
        }
        for parent in &link.parents {
            visit(*parent, chain, edges, visited);
            if let Some(previous) = chain.links.get(*parent) {
                edges.insert(format!("{} → {}", link_label(previous), link_label(link)));
            }
        }
    }
    visit(target, chain, &mut edges, &mut visited);
    format!(
        "Image lineage: {}.",
        edges.into_iter().collect::<Vec<_>>().join("; ")
    )
}

fn children_of(chain: &ImageChain) -> HashMap<usize, Vec<usize>> {
    let mut edges: HashMap<usize, Vec<usize>> = HashMap::new();
    for (index, link) in chain.links.iter().enumerate() {
        for parent in &link.parents {
            edges.entry(*parent).or_default().push(index);
        }
    }
    edges
}

fn render_chain(chain: &ImageChain) -> Vec<String> {
    let mut lines = vec![format!(
        "{} ({})",
        inline(&chain.image),
        location(chain.repository.as_deref(), &chain.path, chain.line)
    )];
    let children = children_of(chain);
    let mut visited = HashSet::new();
    fn tree(
        index: usize,
        indentation: &str,
        chain: &ImageChain,
        children: &HashMap<usize, Vec<usize>>,
        visited: &mut HashSet<usize>,
        lines: &mut Vec<String>,
    ) {
        let Some(link) = chain.links.get(index) else {
            return;
        };
        if !visited.insert(index) {
            lines.push(format!(
                "{indentation}↳ {} (shared stage)",
                link_label(link)
            ));
            return;
        }
        lines.push(format!(
            "{indentation}└─ {} {}",
            link_label(link),
            details(link)
        ));
        for child in children.get(&index).into_iter().flatten() {
            tree(
                *child,
                &format!("{indentation}   "),
                chain,
                children,
                visited,
                lines,
            );
        }
    }
    tree(0, "  ", chain, &children, &mut visited, &mut lines);
    if chain.truncated.unwrap_or(false) {
        lines.push("  … lineage incomplete (cycle or link limit)".into());
    }
    lines
}

pub fn render_lineage_text(result: &ImageLineage) -> String {
    let rendered: Vec<String> = result
        .chains
        .iter()
        .map(|chain| render_chain(chain).join("\n"))
        .collect();
    if rendered.is_empty() {
        "No image declarations found.".into()
    } else {
        rendered.join("\n\n")
    }
}

pub fn render_lineage_mermaid(result: &ImageLineage) -> CoreResult<String> {
    let mut lines = vec!["flowchart TD".to_owned()];
    for (chain_index, chain) in result.chains.iter().enumerate() {
        let root = format!("chain{chain_index}");
        let root_label = format!(
            "{} ({})",
            inline(&chain.image),
            location(chain.repository.as_deref(), &chain.path, chain.line)
        );
        lines.push(format!(
            "  {root}[\"{}\"]",
            escape_mermaid_label(&root_label)?
        ));
        for (index, link) in chain.links.iter().enumerate() {
            let node = format!("{root}_{index}");
            let label = format!("{} {}", link_label(link), details(link));
            lines.push(format!("  {node}[\"{}\"]", escape_mermaid_label(&label)?));
            let parents: Vec<isize> = if link.parents.is_empty() {
                vec![-1]
            } else {
                link.parents.iter().map(|parent| *parent as isize).collect()
            };
            for parent in parents {
                let from = if parent == -1 {
                    root.clone()
                } else {
                    format!("{root}_{parent}")
                };
                lines.push(format!("  {from} --> {node}"));
            }
        }
        if chain.truncated.unwrap_or(false) {
            lines.push(format!(
                "  {root} --> {root}_partial[\"Lineage incomplete\"]"
            ));
        }
    }
    Ok(lines.join("\n"))
}
