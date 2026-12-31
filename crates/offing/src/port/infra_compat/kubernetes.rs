//! Scaffold for `src/infra-compat/kubernetes.ts`.

const SOURCE: &str = "src/infra-compat/kubernetes.ts";

/// ```typescript
/// full(version: string): string | undefined
/// ```
pub fn full(_version_1: &str) -> crate::StubResult<Option<String>> {
    crate::stub(SOURCE, "full")
}

/// ```typescript
/// textFacts(file: RepositoryFile): VersionFact[]
/// ```
pub fn text_facts(_file_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "textFacts")
}

/// ```typescript
/// callback_47_47(text, index)
/// ```
pub fn text_facts_callback_47_47(
    _text_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_47_47")
}

/// ```typescript
/// add(purl: string, value: string | undefined)
/// ```
pub fn text_facts_callback_47_47_add(
    _purl_1: &str,
    _value_2: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "add")
}

/// ```typescript
/// terraformFacts(file: RepositoryFile): VersionFact[]
/// ```
pub fn terraform_facts(_file_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "terraformFacts")
}

/// ```typescript
/// add(purl: string, value: string, line: number)
/// ```
pub fn terraform_facts_add(
    _purl_1: &str,
    _value_2: &str,
    _line_3: f64,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "add")
}

/// ```typescript
/// kubernetesFacts(repository: Repository): Promise<VersionFact[]>
/// ```
pub fn kubernetes_facts(
    _repository_1: &serde_json::Value,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "kubernetesFacts")
}

/// ```typescript
/// callback_83_39(name)
/// ```
pub fn kubernetes_facts_callback_83_39(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_83_39")
}

/// ```typescript
/// callback_84_24(file)
/// ```
pub fn kubernetes_facts_callback_84_24(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_84_24")
}

/// ```typescript
/// controlPlanesFor(component: VersionFact, servers: readonly VersionFact[]): VersionFact[]
/// ```
pub fn control_planes_for(
    _component_1: &serde_json::Value,
    _servers_2: &[serde_json::Value],
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "controlPlanesFor")
}

/// ```typescript
/// callback_92_30(server)
/// ```
pub fn control_planes_for_callback_92_30(
    _server_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_92_30")
}

/// ```typescript
/// callback_94_30(server)
/// ```
pub fn control_planes_for_callback_94_30(
    _server_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_94_30")
}

/// ```typescript
/// evaluateKubernetes(repository: Repository): Promise<Incompatibility[]>
/// ```
pub fn evaluate_kubernetes(
    _repository_1: &serde_json::Value,
) -> crate::StubResult<Vec<crate::types::Incompatibility>> {
    crate::stub(SOURCE, "evaluateKubernetes")
}

/// ```typescript
/// callback_99_32({ purl })
/// ```
pub fn evaluate_kubernetes_callback_99_32(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_99_32")
}

/// ```typescript
/// callback_108_45(candidate)
/// ```
pub fn evaluate_kubernetes_callback_108_45(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_108_45")
}

/// ```typescript
/// callback_109_46(entry)
/// ```
pub fn evaluate_kubernetes_callback_109_46(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_109_46")
}
