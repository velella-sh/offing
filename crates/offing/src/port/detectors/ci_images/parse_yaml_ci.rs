//! Port of `src/detectors/ci-images/parse-yaml-ci.ts`.

use regex::Regex;
use std::sync::LazyLock;

use crate::port::detectors::ci_images::reference::{
    CiParseResult, CiReference, MAXIMUM_INPUT_BYTES, classify_references,
};
use crate::port::detectors::github_actions_matrix::{Node, ScalarValue};
use crate::port::detectors::kubernetes::index::yaml;

fn add_node(node: &Node, runtime: Option<&str>, references: &mut Vec<CiReference>) {
    let Some(scalar) = node.scalar() else { return };
    if yaml::is_alias_scalar(node) {
        return;
    }
    let value = match &scalar.value {
        ScalarValue::Number(_) => scalar.source.clone(),
        ScalarValue::String(text) => Some(text.clone()),
        _ => None,
    };
    let Some(value) = value else { return };
    let line = node.line;
    if let Some(runtime) = runtime {
        references.push(runtime_reference(runtime, &value, line));
    } else {
        references.push(CiReference {
            value,
            line,
            image: None,
        });
    }
}

fn runtime_reference(runtime: &str, version: &str, line: usize) -> CiReference {
    let floating = matches!(
        version,
        "node" | "stable" | "lts/*" | "latest" | "nightly" | "tip" | "master"
    );
    let tag = if floating {
        "latest".to_owned()
    } else {
        let mut tag = version.strip_prefix("ruby-").unwrap_or(version);
        while let Some(without) = tag.strip_suffix(".x") {
            tag = without;
        }
        tag.to_owned()
    };
    CiReference {
        value: format!("{runtime} {version}"),
        line,
        image: Some(format!("{runtime}:{tag}")),
    }
}

fn parse_with(
    contents: &str,
    mut collect: impl FnMut(&Node, &mut dyn FnMut(&Node, Option<&str>)),
) -> CiParseResult {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return CiParseResult::empty();
    }
    let docs = yaml::parse_all(contents);
    if docs.iter().any(Result::is_err) {
        return CiParseResult::empty();
    }
    let mut references: Vec<CiReference> = Vec::new();
    for doc in docs.into_iter().flatten() {
        collect(&doc.contents, &mut |node, runtime| {
            add_node(node, runtime, &mut references);
        });
    }
    classify_references(&references)
}

fn child<'a>(node: &'a Node, key: &str) -> Option<&'a Node> {
    if node.is_map() {
        yaml::map_get_node(node, key)
    } else {
        None
    }
}

fn entries(node: Option<&Node>) -> Vec<&Node> {
    let Some(node) = node else {
        return Vec::new();
    };
    if let Some(items) = node.seq_items() {
        return items.iter().collect();
    }
    if let Some(entries) = node.map_entries() {
        return entries.iter().map(|entry| &entry.value).collect();
    }
    Vec::new()
}

fn every_image<'a>(node: Option<&'a Node>, add: &mut dyn FnMut(&'a Node, Option<&str>)) {
    let Some(node) = node else { return };
    if let Some(items) = node.seq_items() {
        for item in items {
            every_image(Some(item), add);
        }
    }
    let Some(entries) = node.map_entries() else {
        return;
    };
    for entry in entries {
        let Some(key) = entry.key.scalar() else {
            continue;
        };
        if matches!(&key.value, ScalarValue::String(text) if text == "image") {
            let value = if entry.value.is_map() {
                child(&entry.value, "name")
            } else {
                Some(&entry.value)
            };
            if let Some(value) = value {
                add(value, None);
            }
        } else {
            every_image(Some(&entry.value), add);
        }
    }
}

pub fn parse_bitbucket_pipelines(contents: &str) -> CiParseResult {
    parse_with(contents, |root, add| {
        let image = child(root, "image");
        if let Some(image) = image {
            let target = if image.is_map() {
                child(image, "name")
            } else {
                Some(image)
            };
            if let Some(target) = target {
                add(target, None);
            }
        }
        every_image(child(root, "definitions"), &mut |node, runtime| {
            add(node, runtime)
        });
        every_image(child(root, "pipelines"), &mut |node, runtime| {
            add(node, runtime)
        });
    })
}

/// Woodpecker and Drone share one shape: named or listed containers, each with an `image`.
pub fn parse_container_steps(contents: &str) -> CiParseResult {
    parse_with(contents, |root, add| {
        for key in ["clone", "steps", "pipeline", "services"] {
            for step in entries(child(root, key)) {
                if let Some(image) = child(step, "image") {
                    add(image, None);
                }
            }
        }
    })
}

static DOCKER_PLUGIN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:^|/)docker(?:-buildkite-plugin)?(?:\.git)?(?:#|$)")
        .expect("docker plugin regex")
});

fn is_docker_plugin(text: &str) -> bool {
    DOCKER_PLUGIN.is_match(text)
}

fn docker_plugin(node: Option<&Node>, add: &mut dyn FnMut(&Node, Option<&str>)) {
    let Some(node) = node else { return };
    let Some(entries) = node.map_entries() else {
        return;
    };
    for entry in entries {
        let Some(key) = entry.key.scalar() else {
            continue;
        };
        if is_docker_plugin(&key.value.as_js_string())
            && let Some(image) = child(&entry.value, "image")
        {
            add(image, None);
        }
    }
}

fn buildkite_steps(node: Option<&Node>, add: &mut dyn FnMut(&Node, Option<&str>)) {
    for step in entries(node) {
        if let Some(image) = child(step, "image") {
            add(image, None);
        }
        let plugins = child(step, "plugins");
        if let Some(items) = plugins.and_then(Node::seq_items) {
            for plugin in items {
                docker_plugin(Some(plugin), add);
            }
        } else {
            docker_plugin(plugins, add);
        }
        buildkite_steps(child(step, "steps"), add);
    }
}

pub fn parse_buildkite(contents: &str) -> CiParseResult {
    parse_with(contents, |root, add| {
        if let Some(image) = child(root, "image") {
            add(image, None);
        }
        let steps = if root.seq_items().is_some() {
            Some(root)
        } else {
            child(root, "steps")
        };
        buildkite_steps(steps, add);
    })
}

pub fn parse_cloud_build(contents: &str) -> CiParseResult {
    parse_with(contents, |root, add| {
        for step in entries(child(root, "steps")) {
            if let Some(name) = child(step, "name") {
                add(name, None);
            }
        }
    })
}

const TRAVIS_RUNTIMES: [(&str, &str); 7] = [
    ("node_js", "node"),
    ("python", "python"),
    ("rvm", "ruby"),
    ("php", "php"),
    ("go", "golang"),
    ("jdk", "jdk"),
    ("dist", "ubuntu"),
];

fn travis_versions(job: &Node, add: &mut dyn FnMut(&Node, Option<&str>)) {
    for (key, runtime) in TRAVIS_RUNTIMES {
        let node = child(job, key);
        if let Some(items) = node.and_then(Node::seq_items) {
            for item in items {
                add(item, Some(runtime));
            }
        } else if let Some(item) = node {
            add(item, Some(runtime));
        }
    }
}

pub fn parse_travis(contents: &str) -> CiParseResult {
    parse_with(contents, |root, add| {
        travis_versions(root, add);
        for key in ["jobs", "matrix"] {
            let include = child(root, key).and_then(|node| child(node, "include"));
            for job in entries(include) {
                travis_versions(job, add);
            }
        }
    })
}
