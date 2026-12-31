//! Port of `src/detectors/kubernetes/parse-helm.ts`.

use std::sync::OnceLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::port::detectors::github_actions_matrix::{
    Node, Scalar, ScalarValue, map_get, parse_document, utf16_len,
};
use crate::port::required::js_trim;

pub const MAXIMUM_INPUT_BYTES: usize = 1024 * 1024;
pub const MAXIMUM_LINE_LENGTH: usize = 4096;
pub const MAXIMUM_DOCUMENTS: usize = 500;
pub const MAXIMUM_ACTIONS: usize = 20_000;
pub const MAXIMUM_NESTING: usize = 64;
pub const MAXIMUM_DEPENDENCIES: usize = 500;

const MARKER: &str = "\u{0001}";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KubeVersionDeclaration {
    pub kind: String,
    pub value: String,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChartDependencyDeclaration {
    pub kind: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repository: Option<String>,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChartUnclassifiedReference {
    pub value: String,
    pub line: usize,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChartParseResult {
    pub kube_versions: Vec<KubeVersionDeclaration>,
    pub dependencies: Vec<ChartDependencyDeclaration>,
    pub unclassified: Vec<ChartUnclassifiedReference>,
}

impl ChartParseResult {
    fn empty() -> Self {
        Self {
            kube_versions: Vec::new(),
            dependencies: Vec::new(),
            unclassified: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScalarField {
    pub value: String,
    pub line: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiDeclaration {
    pub kind: String,
    pub value: String,
    pub group: String,
    pub version: String,
    pub resource: String,
    pub line: usize,
    pub kind_line: usize,
}

/// Read a scalar string with its line; `None` when the node is not a bounded string.
pub fn scalar_field(node: Option<&Node>) -> Option<ScalarField> {
    let node = node?;
    let Scalar {
        value: ScalarValue::String(raw),
        ..
    } = node.scalar()?
    else {
        return None;
    };
    let value = js_trim(raw);
    if value.is_empty() || utf16_len(value) > 256 {
        return None;
    }
    Some(ScalarField {
        value: value.to_owned(),
        line: node.line,
    })
}

fn read_kube_versions(chart: &Node) -> Vec<KubeVersionDeclaration> {
    let Some(kube) = scalar_field(map_get(chart, "kubeVersion")) else {
        return Vec::new();
    };
    if kube.value.contains("{{") {
        return Vec::new();
    }
    vec![KubeVersionDeclaration {
        kind: "kubeVersion".to_owned(),
        value: kube.value,
        line: kube.line,
    }]
}

/// The first dependency field that is a template action, which keeps the dependency unclassified.
pub fn templated_field(fields: &[Option<ScalarField>]) -> Option<ScalarField> {
    fields
        .iter()
        .flatten()
        .find(|field| field.value.contains("{{"))
        .cloned()
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ChartDependencyEntry {
    Dependency(ChartDependencyDeclaration),
    Unclassified(ChartUnclassifiedReference),
}

/// One dependency entry as a declaration, an unclassified reference, or nothing to report.
pub fn read_dependency(item: &Node) -> Option<ChartDependencyEntry> {
    let name = scalar_field(map_get(item, "name"))?;
    let version = scalar_field(map_get(item, "version"));
    let repository = scalar_field(map_get(item, "repository"));
    if let Some(templated) =
        templated_field(&[Some(name.clone()), version.clone(), repository.clone()])
    {
        return Some(ChartDependencyEntry::Unclassified(
            ChartUnclassifiedReference {
                value: templated.value,
                line: templated.line,
                reason:
                    "the dependency field is a Helm template action, which Offing does not evaluate"
                        .to_owned(),
            },
        ));
    }
    if let Some(repository) = &repository
        && repository.value.starts_with('@')
    {
        return Some(ChartDependencyEntry::Unclassified(
            ChartUnclassifiedReference {
                value: repository.value.clone(),
                line: repository.line,
                reason: "Helm repository aliases are not resolved".to_owned(),
            },
        ));
    }
    Some(ChartDependencyEntry::Dependency(
        ChartDependencyDeclaration {
            kind: "dependency".to_owned(),
            name: name.value,
            version: version.map(|field| field.value),
            repository: repository.map(|field| field.value),
            line: name.line,
        },
    ))
}

/// The bounded `dependencies` of a `Chart.yaml`, split into declarations and unclassified references.
pub fn read_dependencies(
    chart: &Node,
) -> (
    Vec<ChartDependencyDeclaration>,
    Vec<ChartUnclassifiedReference>,
) {
    let mut dependencies = Vec::new();
    let mut unclassified = Vec::new();
    let Some(node) = map_get(chart, "dependencies") else {
        return (dependencies, unclassified);
    };
    let Some(items) = node.seq_items() else {
        return (dependencies, unclassified);
    };
    for item in items {
        if dependencies.len() + unclassified.len() >= MAXIMUM_DEPENDENCIES {
            break;
        }
        if !item.is_map() {
            continue;
        }
        let Some(entry) = read_dependency(item) else {
            continue;
        };
        match entry {
            ChartDependencyEntry::Dependency(dependency) => dependencies.push(dependency),
            ChartDependencyEntry::Unclassified(reference) => unclassified.push(reference),
        }
    }
    (dependencies, unclassified)
}

/// Read the top-level `kubeVersion` and `dependencies` of a `Chart.yaml`.
pub fn parse_chart(contents: &str) -> ChartParseResult {
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return ChartParseResult::empty();
    }
    let Some(document) = parse_document(contents) else {
        return ChartParseResult::empty();
    };
    if !document.contents.is_map() {
        return ChartParseResult::empty();
    }
    let (dependencies, unclassified) = read_dependencies(&document.contents);
    ChartParseResult {
        kube_versions: read_kube_versions(&document.contents),
        dependencies,
        unclassified,
    }
}

fn is_js_whitespace(character: char) -> bool {
    character.is_whitespace()
        || matches!(
            character,
            '\u{feff}'
                | '\u{00a0}'
                | '\u{1680}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
        )
}

fn skip_js_whitespace(text: &str) -> &str {
    text.trim_start_matches(is_js_whitespace)
}

fn trim_end_js_whitespace(text: &str) -> &str {
    text.trim_end_matches(is_js_whitespace)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Action {
    pub text: String,
    /// Zero-based line where the action starts.
    pub line: usize,
}

/// Start of the action's text after `{{`; Helm honors a trim marker only before whitespace.
pub fn action_start(contents: &str, open: usize) -> usize {
    let cursor = open + 2;
    if contents.as_bytes().get(cursor) == Some(&b'-') {
        let after = contents
            .get(cursor + 1..)
            .and_then(|text| text.chars().next());
        if after.is_some_and(is_js_whitespace) {
            return cursor + 2;
        }
    }
    cursor
}

pub fn comment_action_end(contents: &str, cursor: usize) -> Option<usize> {
    let close = cursor + contents.get(cursor..)?.find("*/")?;
    let tail = &contents[close + 2..];
    let after_space = skip_js_whitespace(tail);
    let mut consumed = tail.len() - after_space.len();
    let mut rest = after_space;
    if let Some(stripped) = rest.strip_prefix('-') {
        consumed += 1;
        rest = stripped;
        let after_dash_space = skip_js_whitespace(rest);
        consumed += rest.len() - after_dash_space.len();
        rest = after_dash_space;
    } else {
        rest = after_space;
    }
    if rest.starts_with("}}") {
        return Some(close + 2 + consumed + 2);
    }
    None
}

/// The index just past the `}}` that closes an expression, skipping quoted and raw strings.
pub fn expression_action_end(contents: &str, cursor: usize) -> Option<usize> {
    let mut quote: Option<char> = None;
    let mut chars = contents.get(cursor..)?.char_indices();
    while let Some((offset, character)) = chars.next() {
        let position = cursor + offset;
        if let Some(active) = quote {
            if character == '\\' && active == '"' {
                chars.next();
            } else if character == active {
                quote = None;
            }
        } else if character == '"' || character == '`' {
            quote = Some(character);
        } else if character == '}' && contents.as_bytes().get(position + 1) == Some(&b'}') {
            return Some(position + 2);
        }
    }
    None
}

/// The index just past the action that starts at `open`, or `None` when it is unterminated.
pub fn action_end(contents: &str, open: usize) -> Option<usize> {
    let cursor = action_start(contents, open);
    if skip_js_whitespace(contents.get(cursor..)?).starts_with("/*") {
        comment_action_end(contents, cursor)
    } else {
        expression_action_end(contents, cursor)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MaskedAction {
    /// Text between the delimiters, with trim markers removed.
    pub text: String,
    pub comment: bool,
    pub end: usize,
    pub newlines: usize,
}

pub fn count_newlines(text: &str) -> usize {
    text.bytes().filter(|byte| *byte == b'\n').count()
}

/// One action's text and bounds; `None` when it is unterminated or over the limit.
pub fn read_masked_action(contents: &str, open: usize, taken: usize) -> Option<MaskedAction> {
    let end = action_end(contents, open)?;
    if taken >= MAXIMUM_ACTIONS {
        return None;
    }
    let raw = contents.get(open..end)?;
    let body = raw.strip_prefix("{{").unwrap_or(raw);
    let body = body.strip_prefix('-').unwrap_or(body);
    let body = skip_js_whitespace(body);
    let body = body.strip_suffix("}}").unwrap_or(body);
    let body = match body.strip_suffix('-') {
        Some(without_dash) => trim_end_js_whitespace(without_dash),
        None => trim_end_js_whitespace(body),
    };
    let text = body.to_owned();
    Some(MaskedAction {
        comment: text.starts_with("/*"),
        text,
        end,
        newlines: count_newlines(raw),
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MaskResult {
    pub masked: String,
    pub actions: Vec<Action>,
}

/// Replace every `{{ ... }}` with a marker, keeping line count; `None` when one is unterminated.
pub fn mask_actions(contents: &str, preserve: bool) -> Option<MaskResult> {
    let mut actions = Vec::new();
    let mut masked = String::new();
    let mut line = 0usize;
    let mut index = 0usize;
    while index < contents.len() {
        let Some(relative_open) = contents[index..].find("{{") else {
            masked.push_str(&contents[index..]);
            break;
        };
        let open = index + relative_open;
        let before = &contents[index..open];
        masked.push_str(before);
        line += count_newlines(before);
        let action = read_masked_action(contents, open, actions.len())?;
        if !action.comment {
            actions.push(Action {
                text: action.text.clone(),
                line,
            });
        }
        if action.comment {
            masked.push_str(&"\n".repeat(action.newlines));
        } else if preserve {
            masked.push_str(&contents[open..action.end]);
        } else {
            masked.push_str(MARKER);
            masked.push_str(&"\n".repeat(action.newlines));
        }
        line += action.newlines;
        index = action.end;
    }
    Some(MaskResult { masked, actions })
}

/// Whether a block condition can depend on what the cluster serves.
pub fn asks_cluster(condition: &str) -> bool {
    static CAPABILITIES: OnceLock<Regex> = OnceLock::new();
    static CALLS: OnceLock<Regex> = OnceLock::new();
    let capabilities =
        CAPABILITIES.get_or_init(|| Regex::new(r"\.Capabilities\b").expect("capabilities regex"));
    let calls =
        CALLS.get_or_init(|| Regex::new(r"\b(include|template|tpl|lookup)\b").expect("call regex"));
    capabilities.is_match(condition) || calls.is_match(condition)
}

#[derive(Clone, Copy)]
struct Frame {
    chain: bool,
    guarded: bool,
}

/// Per-line flag: is the declaration dynamic at the start of this line. `None` when blocks are unbalanced.
pub fn guard_by_line(actions: &[Action], line_count: usize) -> Option<Vec<bool>> {
    static WORD: OnceLock<Regex> = OnceLock::new();
    let word = WORD.get_or_init(|| {
        Regex::new(r"(?s)^(else\s+(?:if|with)|else|if|with|range|define|block|end)\b\s*(.*)$")
            .expect("template keyword regex")
    });
    let mut guarded = vec![false; line_count + 1];
    let mut stack: Vec<Frame> = Vec::new();
    let mut cursor = 0usize;
    for (line, guard) in guarded.iter_mut().enumerate() {
        *guard = stack.iter().any(|frame| frame.guarded);
        while cursor < actions.len() && actions[cursor].line == line {
            let text = actions[cursor].text.clone();
            cursor += 1;
            let Some(captures) = word.captures(&text) else {
                continue;
            };
            let keyword = captures
                .get(1)
                .map(|capture| capture.as_str())
                .unwrap_or("");
            let condition = captures
                .get(2)
                .map(|capture| capture.as_str())
                .unwrap_or("");
            if keyword == "end" {
                stack.pop()?;
            } else if keyword.starts_with("else") {
                let top = stack.last_mut()?;
                top.chain = top.chain || asks_cluster(condition);
                top.guarded = top.chain;
            } else {
                if stack.len() >= MAXIMUM_NESTING {
                    return None;
                }
                let chain = keyword == "define" || keyword == "block" || asks_cluster(condition);
                stack.push(Frame {
                    chain,
                    guarded: chain,
                });
            }
        }
    }
    if stack.is_empty() {
        Some(guarded)
    } else {
        None
    }
}

/// A plain or quoted scalar with no markers and no trailing comment.
pub fn literal_value(raw: &str) -> Option<String> {
    static QUOTED: OnceLock<Regex> = OnceLock::new();
    static PLAIN_COMMENT: OnceLock<Regex> = OnceLock::new();
    let text = js_trim(raw);
    if text.contains(MARKER) {
        return None;
    }
    let quoted = QUOTED.get_or_init(|| {
        Regex::new(r#"^(?:"([^"\\]*)"|'([^']*)')\s*(?:#.*)?$"#).expect("quoted scalar regex")
    });
    if let Some(captures) = quoted.captures(text) {
        let value = captures
            .get(1)
            .or_else(|| captures.get(2))
            .map(|capture| capture.as_str())
            .unwrap_or("");
        return Some(js_trim(value).to_owned());
    }
    if let Some(first) = text.chars().next()
        && "&*!|>%@`,[\\]{}\"'".contains(first)
    {
        return None;
    }
    let plain_comment =
        PLAIN_COMMENT.get_or_init(|| Regex::new(r"\s+#.*$").expect("plain comment regex"));
    let plain = plain_comment.replace(text, "");
    let plain = js_trim(&plain);
    if plain.is_empty() {
        None
    } else {
        Some(plain.to_owned())
    }
}

fn split_lines_like_js(text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    let mut chars = text.chars().peekable();
    while let Some(character) = chars.next() {
        if character == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            lines.push(std::mem::take(&mut current));
        } else if character == '\n' {
            lines.push(std::mem::take(&mut current));
        } else {
            current.push(character);
        }
    }
    lines.push(current);
    lines
}

/// Template lines with Helm comments stripped and define/block bodies blanked, preserving line numbers.
pub fn visible_template_lines(contents: &str) -> Option<Vec<String>> {
    let result = mask_actions(contents, true)?;
    let lines = split_lines_like_js(&result.masked);
    let guarded = guard_by_line(&result.actions, lines.len().saturating_sub(1))?;
    Some(
        lines
            .into_iter()
            .enumerate()
            .map(|(index, line)| {
                if guarded.get(index).copied().unwrap_or(false) {
                    String::new()
                } else {
                    line
                }
            })
            .collect(),
    )
}

#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    pub value: Option<String>,
    pub line: usize,
}

struct ApiParts {
    group: String,
    version: String,
}

fn split_api_version(value: &str) -> Option<ApiParts> {
    static GROUP: OnceLock<Regex> = OnceLock::new();
    static VERSION: OnceLock<Regex> = OnceLock::new();
    let maximum = 253 + 1 + 63;
    if value.is_empty() || utf16_len(value) > maximum {
        return None;
    }
    let group_regex = GROUP
        .get_or_init(|| Regex::new(r"\A[a-z0-9](?:[a-z0-9.-]*[a-z0-9])?\z").expect("group regex"));
    let version_regex =
        VERSION.get_or_init(|| Regex::new(r"\A[a-z0-9][a-z0-9.-]*\z").expect("version regex"));
    let slash = value.rfind('/');
    let (group, version) = match slash {
        Some(index) => (&value[..index], &value[index + 1..]),
        None => ("", value),
    };
    if slash.is_some() && (utf16_len(group) > 253 || !group_regex.is_match(group)) {
        return None;
    }
    if !version_regex.is_match(version) {
        return None;
    }
    Some(ApiParts {
        group: group.to_owned(),
        version: version.to_owned(),
    })
}

fn is_kind(value: &str) -> bool {
    static KIND: OnceLock<Regex> = OnceLock::new();
    KIND.get_or_init(|| Regex::new(r"\A[A-Za-z][A-Za-z0-9]{0,62}\z").expect("kind regex"))
        .is_match(value)
}

/// The declaration of a document with exactly one literal apiVersion and one literal kind.
pub fn paired_declaration(
    api_versions: &[Candidate],
    kinds: &[Candidate],
) -> Option<ApiDeclaration> {
    if api_versions.len() != 1 || kinds.len() != 1 {
        return None;
    }
    let api_version = &api_versions[0];
    let kind = &kinds[0];
    let parts = api_version.value.as_deref().and_then(split_api_version)?;
    let resource = kind.value.clone()?;
    if !is_kind(&resource) {
        return None;
    }
    Some(ApiDeclaration {
        kind: "api".to_owned(),
        value: api_version.value.clone()?,
        group: parts.group,
        version: parts.version,
        resource,
        line: api_version.line,
        kind_line: kind.line,
    })
}

fn flush_declarations(
    api_versions: &mut Vec<Candidate>,
    kinds: &mut Vec<Candidate>,
    declarations: &mut Vec<ApiDeclaration>,
) {
    if let Some(declaration) = paired_declaration(api_versions, kinds) {
        declarations.push(declaration);
    }
    api_versions.clear();
    kinds.clear();
}

/// Read literal `apiVersion` and `kind` pairs from a Helm template without rendering it.
pub fn parse_template(contents: &str) -> Vec<ApiDeclaration> {
    static DOCUMENT_SEPARATOR: OnceLock<Regex> = OnceLock::new();
    static KEY: OnceLock<Regex> = OnceLock::new();
    if contents.len() > MAXIMUM_INPUT_BYTES {
        return Vec::new();
    }
    let Some(result) = mask_actions(contents, false) else {
        return Vec::new();
    };
    let lines = split_lines_like_js(&result.masked);
    let Some(guarded) = guard_by_line(&result.actions, lines.len().saturating_sub(1)) else {
        return Vec::new();
    };
    let separator = DOCUMENT_SEPARATOR
        .get_or_init(|| Regex::new(r"^---(?:\s+#.*|\s*)$").expect("document separator regex"));
    let key_regex =
        KEY.get_or_init(|| Regex::new(r"^(apiVersion|kind):(.*)$").expect("template key regex"));
    let mut declarations = Vec::new();
    let mut documents = 1usize;
    let mut api_versions = Vec::new();
    let mut kinds = Vec::new();
    for (index, text) in lines.iter().enumerate() {
        if utf16_len(text) > MAXIMUM_LINE_LENGTH {
            continue;
        }
        if separator.is_match(text) {
            flush_declarations(&mut api_versions, &mut kinds, &mut declarations);
            documents += 1;
            if documents > MAXIMUM_DOCUMENTS {
                return Vec::new();
            }
            continue;
        }
        let Some(captures) = key_regex.captures(text) else {
            continue;
        };
        let key = captures
            .get(1)
            .map(|capture| capture.as_str())
            .unwrap_or("");
        let value_text = captures
            .get(2)
            .map(|capture| capture.as_str())
            .unwrap_or("");
        let value = if guarded.get(index).copied().unwrap_or(false) {
            None
        } else {
            literal_value(value_text)
        };
        let candidate = Candidate {
            value,
            line: index + 1,
        };
        if key == "apiVersion" {
            api_versions.push(candidate);
        } else {
            kinds.push(candidate);
        }
    }
    flush_declarations(&mut api_versions, &mut kinds, &mut declarations);
    declarations
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHART_POSITIVE: &str = include_str!(
        "../../../../../../tests/fixtures/kubernetes/positive/helm/mychart/Chart.yaml"
    );
    const CHART_ZERO: &str =
        include_str!("../../../../../../tests/fixtures/kubernetes/zero/helm/mychart/Chart.yaml");
    const CHART_NEGATIVE: &str = include_str!(
        "../../../../../../tests/fixtures/kubernetes/negative/helm/mychart/Chart.yaml"
    );
    const CHART_MALFORMED: &str = include_str!(
        "../../../../../../tests/fixtures/kubernetes/malformed/helm/mychart/Chart.yaml"
    );
    const TEMPLATE_POSITIVE: &str = include_str!(
        "../../../../../../tests/fixtures/kubernetes/positive/helm/mychart/templates/ingress.yaml"
    );
    const TEMPLATE_CRONJOB: &str = include_str!(
        "../../../../../../tests/fixtures/kubernetes/positive/helm/mychart/templates/cronjob.yml"
    );
    const TEMPLATE_DEPLOYMENT: &str = include_str!(
        "../../../../../../tests/fixtures/kubernetes/zero/helm/mychart/templates/deployment.yaml"
    );
    const TEMPLATE_NEGATIVE_INGRESS: &str = include_str!(
        "../../../../../../tests/fixtures/kubernetes/negative/helm/mychart/templates/ingress.yaml"
    );
    const TEMPLATE_DYNAMIC: &str = include_str!(
        "../../../../../../tests/fixtures/kubernetes/negative/helm/mychart/templates/dynamic.yaml"
    );
    const TEMPLATE_HELPERS: &str = include_str!(
        "../../../../../../tests/fixtures/kubernetes/negative/helm/mychart/templates/_helpers.tpl"
    );
    const TEMPLATE_MALFORMED: &str = include_str!(
        "../../../../../../tests/fixtures/kubernetes/malformed/helm/mychart/templates/cronjob.yaml"
    );

    #[test]
    fn reads_chart_kube_version_and_dependencies() {
        assert_eq!(
            parse_chart(CHART_POSITIVE),
            ChartParseResult {
                kube_versions: vec![KubeVersionDeclaration {
                    kind: "kubeVersion".to_owned(),
                    value: ">=1.19.0-0 <1.22.0-0".to_owned(),
                    line: 6,
                }],
                dependencies: vec![ChartDependencyDeclaration {
                    kind: "dependency".to_owned(),
                    name: "redis".to_owned(),
                    version: Some("10.5.7".to_owned()),
                    repository: Some("https://charts.helm.sh/stable".to_owned()),
                    line: 8,
                }],
                unclassified: Vec::new(),
            }
        );
        let zero = parse_chart(CHART_ZERO);
        assert_eq!(zero.kube_versions, Vec::new());
        assert_eq!(zero.dependencies.len(), 1);
        assert_eq!(zero.dependencies[0].line, 5);
        let negative = parse_chart(CHART_NEGATIVE);
        assert_eq!(
            negative.unclassified,
            [
                ChartUnclassifiedReference {
                    value: "{{ .Values.dep }}".to_owned(),
                    line: 8,
                    reason: "the dependency field is a Helm template action, which Offing does not evaluate".to_owned(),
                },
                ChartUnclassifiedReference {
                    value: "@stable".to_owned(),
                    line: 13,
                    reason: "Helm repository aliases are not resolved".to_owned(),
                },
            ]
        );
        for contents in [
            "kubeVersion: 1\n",
            "kubeVersion: {{ .x }}\n",
            "kubeVersion: ''\n",
            "- kubeVersion: '>=1'\n",
            "kubeVersion: [a]\n",
        ] {
            assert_eq!(
                parse_chart(contents),
                ChartParseResult::empty(),
                "{contents}"
            );
        }
        assert_eq!(parse_chart(CHART_MALFORMED), ChartParseResult::empty());
        assert_eq!(parse_chart("{"), ChartParseResult::empty());
        assert_eq!(parse_chart("[[["), ChartParseResult::empty());
    }

    #[test]
    fn skips_unusable_dependencies_and_bounds_them() {
        let source = "kubeVersion: '>=1.20.0'\ndependencies:\n  - version: 1.0.0\n  - name: redis\n    repository: https://charts.helm.sh/stable\n  - name: mysql\n    version: '{{ .Values.mysql }}'\n    repository: '@stable'\n  - name: postgresql\n    version: 12.1.0\n    repository: '{{ .Values.repo }}'\n  - just a string\n";
        let parsed = parse_chart(source);
        assert_eq!(parsed.kube_versions.len(), 1);
        assert_eq!(parsed.kube_versions[0].line, 1);
        assert_eq!(parsed.dependencies.len(), 1);
        assert_eq!(parsed.dependencies[0].name, "redis");
        assert_eq!(parsed.dependencies[0].version, None);
        assert_eq!(parsed.dependencies[0].line, 4);
        assert_eq!(
            parsed
                .unclassified
                .iter()
                .map(|item| item.line)
                .collect::<Vec<_>>(),
            [7, 11]
        );
        let dependency =
            "  - name: a\n    version: '1.0.0'\n    repository: 'https://charts.helm.sh/stable'\n";
        assert_eq!(
            parse_chart(&format!("dependencies:\n{dependency}"))
                .dependencies
                .len(),
            1
        );
        assert_eq!(
            parse_chart(&format!(
                "dependencies:\n{}",
                dependency.repeat(MAXIMUM_DEPENDENCIES + 1)
            ))
            .dependencies
            .len(),
            MAXIMUM_DEPENDENCIES
        );
    }

    #[test]
    fn reads_positive_templates_and_drops_dynamic_ones() {
        assert_eq!(
            parse_template(TEMPLATE_POSITIVE),
            [ApiDeclaration {
                kind: "api".to_owned(),
                value: "networking.k8s.io/v1beta1".to_owned(),
                group: "networking.k8s.io".to_owned(),
                version: "v1beta1".to_owned(),
                resource: "Ingress".to_owned(),
                line: 2,
                kind_line: 3,
            }]
        );
        assert_eq!(parse_template(TEMPLATE_CRONJOB)[0].line, 1);
        assert_eq!(parse_template(TEMPLATE_DEPLOYMENT)[0].value, "apps/v1");
        assert!(parse_template(TEMPLATE_NEGATIVE_INGRESS).is_empty());
        assert!(parse_template(TEMPLATE_DYNAMIC).is_empty());
        assert!(parse_template(TEMPLATE_HELPERS).is_empty());
        assert!(parse_template(TEMPLATE_MALFORMED).is_empty());
    }

    #[test]
    fn guards_branches_strings_comments_and_bounds() {
        let source = [
            "{{- /*",
            "  a comment that spans lines",
            "*/ -}}",
            "apiVersion: batch/v1beta1 # legacy",
            "kind: CronJob",
            "metadata:",
            "  name: {{ include \"x\" . |",
            "    quote }}",
            "---",
            "apiVersion: \"policy/v1beta1\"",
            "kind: 'PodSecurityPolicy'",
        ]
        .join("\n");
        let parsed = parse_template(&source);
        assert_eq!(
            parsed
                .iter()
                .map(|entry| (entry.value.as_str(), entry.line, entry.kind_line))
                .collect::<Vec<_>>(),
            [("batch/v1beta1", 4, 5), ("policy/v1beta1", 10, 11)]
        );
        let legacy = "apiVersion: extensions/v1beta1\nkind: Ingress\n";
        for guard in [
            "{{- if include \"x.stable\" . }}",
            "{{- if eq (include \"x.api\" .) \"v1\" }}",
            "{{- if tpl .Values.cond . }}",
            "{{- if lookup \"v1\" \"Namespace\" \"\" \"x\" }}",
            "{{- if semverCompare \">=1.19-0\" .Capabilities.KubeVersion.GitVersion }}",
            "{{- define \"x.legacy\" }}",
            "{{- block \"x\" . }}",
            "{{- with .Capabilities }}",
            "{{- range .Capabilities.APIVersions }}",
        ] {
            assert!(
                parse_template(&format!("{guard}\n{legacy}{{{{ end }}}}\n")).is_empty(),
                "{guard}"
            );
        }
        let strings = "{{ printf \"%s}}\" \"x\" }}\n{{ `raw }} content` }}\n{{-3 }}\napiVersion: batch/v1beta1\nkind: CronJob\n";
        assert_eq!(parse_template(strings)[0].line, 4);
        for junk in [
            "",
            "{{",
            "{{ end }}",
            "{{ if .x }}apiVersion: batch/v1beta1\nkind: CronJob\n",
            "{{ \"unterminated }}",
            "{{/* unterminated",
            "{{/* c */ x }}",
            "}}{{",
        ] {
            assert!(parse_template(junk).is_empty(), "{junk:?}");
        }
        let pair = "apiVersion: batch/v1beta1\nkind: CronJob\n";
        let documents = |count: usize| {
            std::iter::repeat_n(pair, count)
                .collect::<Vec<_>>()
                .join("---\n")
        };
        assert!(parse_template(&documents(MAXIMUM_DOCUMENTS + 1)).is_empty());
        assert_eq!(
            parse_template(&documents(MAXIMUM_DOCUMENTS)).len(),
            MAXIMUM_DOCUMENTS
        );
    }

    #[test]
    fn handles_capability_chains_duplicates_and_nesting_bounds() {
        let source = [
            "{{- if .Values.a }}",
            "apiVersion: batch/v1beta1",
            "kind: CronJob",
            "{{- else if .Capabilities.APIVersions.Has \"batch/v1\" }}",
            "apiVersion: batch/v1",
            "kind: CronJob",
            "{{- else }}",
            "apiVersion: batch/v1beta1",
            "kind: CronJob",
            "{{- end }}",
        ]
        .join("\n");
        assert!(parse_template(&source).is_empty());
        let separate = [
            "{{- if .Capabilities.APIVersions.Has \"x\" }}",
            "apiVersion: batch/v1beta1",
            "kind: CronJob",
            "{{- end }}",
            "---",
            "apiVersion: policy/v1beta1",
            "kind: PodDisruptionBudget",
        ]
        .join("\n");
        assert_eq!(parse_template(&separate)[0].line, 6);
        for contents in [
            "apiVersion: batch/v1beta1\napiVersion: batch/v1\nkind: CronJob\n",
            "apiVersion: batch/v1beta1\nkind: CronJob\nkind: Job\n",
            "  apiVersion: batch/v1beta1\n  kind: CronJob\n",
            "apiVersion: batch/v1beta1\n",
            "apiVersion: |\nkind: CronJob\n",
            "apiVersion: *x\nkind: CronJob\n",
        ] {
            assert!(parse_template(contents).is_empty(), "{contents:?}");
        }
        let pair = "apiVersion: batch/v1beta1\nkind: CronJob\n";
        assert!(
            parse_template(&format!(
                "{}\n{pair}{}",
                "{{ if .x }}".repeat(MAXIMUM_NESTING + 1),
                "{{ end }}".repeat(MAXIMUM_NESTING + 1)
            ))
            .is_empty()
        );
        assert_eq!(
            parse_template(&format!(
                "{}\n{pair}{}",
                "{{ if .x }}".repeat(MAXIMUM_NESTING),
                "{{ end }}".repeat(MAXIMUM_NESTING)
            ))
            .len(),
            1
        );
        assert_eq!(
            parse_template("{{- if .Values.x }}\r\napiVersion: batch/v1beta1\r\nkind: CronJob\r\n{{- end }}\r\n")[0].line,
            2
        );
    }

    #[test]
    fn visible_lines_literal_values_and_bounds() {
        let source = [
            "{{- define \"x\" }}",
            "spec:",
            "{{- end }}",
            "{{- /*",
            "matchLabels: {}",
            "*/}}",
            "apiVersion: v1",
            "",
        ]
        .join("\n");
        let lines = visible_template_lines(&source).unwrap();
        assert_eq!(&lines[1..6], ["", "", "", "", ""]);
        assert_eq!(lines[6], "apiVersion: v1");
        assert_eq!(
            visible_template_lines("matchLabels: {} {{- /* none */}}\n").unwrap(),
            ["matchLabels: {} ", ""]
        );
        assert_eq!(
            literal_value(" batch/v1beta1 # legacy"),
            Some("batch/v1beta1".to_owned())
        );
        assert_eq!(
            literal_value("\"policy/v1beta1\""),
            Some("policy/v1beta1".to_owned())
        );
        assert_eq!(
            literal_value("'PodSecurityPolicy'"),
            Some("PodSecurityPolicy".to_owned())
        );
        assert_eq!(literal_value("|"), None);
        assert_eq!(literal_value("*x"), None);
        assert_eq!(literal_value("\u{0001}x"), None);
        let pair = "apiVersion: batch/v1beta1\nkind: CronJob\n";
        assert!(
            parse_template(&format!("# {}\n{pair}", "x".repeat(MAXIMUM_INPUT_BYTES))).is_empty()
        );
        assert_eq!(
            parse_template(&format!("{}\n{pair}", "x".repeat(MAXIMUM_LINE_LENGTH + 1))).len(),
            1
        );
        assert!(
            parse_template(&format!(
                "apiVersion: {}\nkind: CronJob\n",
                "a".repeat(MAXIMUM_LINE_LENGTH)
            ))
            .is_empty()
        );
        assert!(
            parse_template(&format!(
                "{}\n{pair}",
                "{{ x }}".repeat(MAXIMUM_ACTIONS + 1)
            ))
            .is_empty()
        );
        assert_eq!(
            parse_chart(&format!(
                "# {}\nkubeVersion: \">=1.0.0\"\n",
                "x".repeat(MAXIMUM_INPUT_BYTES)
            )),
            ChartParseResult::empty()
        );
    }
}
