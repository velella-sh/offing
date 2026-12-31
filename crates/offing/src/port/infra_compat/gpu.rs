//! Scaffold for `src/infra-compat/gpu.ts`.

const SOURCE: &str = "src/infra-compat/gpu.ts";

/// ```typescript
/// imageFacts(file: RepositoryFile, value: string, line: number): VersionFact[]
/// ```
pub fn image_facts(
    _file_1: &serde_json::Value,
    _value_2: &str,
    _line_3: f64,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "imageFacts")
}

/// ```typescript
/// dockerfileFacts(file: RepositoryFile): VersionFact[]
/// ```
pub fn dockerfile_facts(_file_1: &serde_json::Value) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "dockerfileFacts")
}

/// ```typescript
/// callback_42_57(declaration)
/// ```
pub fn dockerfile_facts_callback_42_57(
    _declaration_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_42_57")
}

/// ```typescript
/// callback_45_58(text, index)
/// ```
pub fn dockerfile_facts_callback_45_58(
    _text_1: &serde_json::Value,
    _index_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_45_58")
}

/// ```typescript
/// frameworkResults(framework: VersionFact, other: VersionFact)
/// ```
pub fn framework_results(
    _framework_1: &serde_json::Value,
    _other_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "frameworkResults")
}

/// ```typescript
/// callback_59_32(version)
/// ```
pub fn framework_results_callback_59_32(
    _version_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_59_32")
}

/// ```typescript
/// frameworkPair(framework: VersionFact, other: VersionFact): Incompatibility | undefined
/// ```
pub fn framework_pair(
    _framework_1: &serde_json::Value,
    _other_2: &serde_json::Value,
) -> crate::StubResult<Option<crate::types::Incompatibility>> {
    crate::stub(SOURCE, "frameworkPair")
}

/// ```typescript
/// callback_74_31(result)
/// ```
pub fn framework_pair_callback_74_31(
    _result_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_74_31")
}

/// ```typescript
/// cudaPair(cuda: VersionFact, driver: VersionFact): Incompatibility | undefined
/// ```
pub fn cuda_pair(
    _cuda_1: &serde_json::Value,
    _driver_2: &serde_json::Value,
) -> crate::StubResult<Option<crate::types::Incompatibility>> {
    crate::stub(SOURCE, "cudaPair")
}

/// ```typescript
/// callback_90_35(requirement)
/// ```
pub fn cuda_pair_callback_90_35(
    _requirement_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_90_35")
}

/// ```typescript
/// evaluateGpu(repository: Repository, versionFacts: readonly VersionFact[]): Promise<Incompatibility[]>
/// ```
pub fn evaluate_gpu(
    _repository_1: &serde_json::Value,
    _version_facts_2: &[serde_json::Value],
) -> crate::StubResult<Vec<crate::types::Incompatibility>> {
    crate::stub(SOURCE, "evaluateGpu")
}

/// ```typescript
/// callback_98_45(name)
/// ```
pub fn evaluate_gpu_callback_98_45(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_98_45")
}

/// ```typescript
/// callback_100_30({ purl })
/// ```
pub fn evaluate_gpu_callback_100_30(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_100_30")
}

/// ```typescript
/// callback_101_32({ purl })
/// ```
pub fn evaluate_gpu_callback_101_32(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_101_32")
}

/// ```typescript
/// callback_103_40({ purl })
/// ```
pub fn evaluate_gpu_callback_103_40(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_103_40")
}

/// ```typescript
/// callback_109_23(entry)
/// ```
pub fn evaluate_gpu_callback_109_23(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_109_23")
}
