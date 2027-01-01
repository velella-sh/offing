//! Port of `src/detectors/npm/dependency-graph.ts`.

use crate::port::detectors::npm::lockfiles::shared::DependencyGraph;

pub fn sort_js(items: &mut [String]) {
    items.sort_by(|left, right| left.encode_utf16().cmp(right.encode_utf16()));
}

pub fn shortest_dependency_path(
    graph: &DependencyGraph,
    direct: &[String],
    target: &str,
) -> Option<Vec<String>> {
    let mut parent: std::collections::HashMap<String, Option<String>> =
        std::collections::HashMap::new();
    let mut frontier = direct.to_vec();
    sort_js(&mut frontier);
    for name in &frontier {
        parent.insert(name.clone(), None);
    }
    while !frontier.is_empty() && !parent.contains_key(target) {
        let mut next = Vec::new();
        for name in &frontier {
            let mut dependencies: Vec<String> = graph
                .get(name)
                .map(|items| items.iter().cloned().collect())
                .unwrap_or_default();
            sort_js(&mut dependencies);
            for dependency in dependencies {
                if parent.contains_key(&dependency) {
                    continue;
                }
                parent.insert(dependency.clone(), Some(name.clone()));
                next.push(dependency);
            }
        }
        frontier = next;
    }
    if !parent.contains_key(target) {
        return None;
    }
    let mut path = Vec::new();
    let mut current = Some(target.to_owned());
    while let Some(name) = current {
        let next = parent.get(&name).cloned().flatten();
        path.push(name);
        current = next;
    }
    path.reverse();
    Some(path)
}
