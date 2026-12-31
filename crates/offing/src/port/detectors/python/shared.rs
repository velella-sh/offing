//! Scaffold for `src/detectors/python/shared.ts`.

const SOURCE: &str = "src/detectors/python/shared.ts";

/// ```typescript
/// asRecord(value: unknown): UnknownRecord | undefined
/// ```
pub fn as_record(_value_1: &serde_json::Value) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "asRecord")
}

/// ```typescript
/// normalizePackageName(value: string): string
/// ```
pub fn normalize_package_name(_value_1: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "normalizePackageName")
}

/// ```typescript
/// lineContaining(contents: string, needle: string): number
/// ```
pub fn line_containing(_contents_1: &str, _needle_2: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "lineContaining")
}

/// ```typescript
/// callback_18_51(line)
/// ```
pub fn line_containing_callback_18_51(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_18_51")
}

/// ```typescript
/// keyDeclarationLine(contents: string, key: string): number
/// ```
pub fn key_declaration_line(_contents_1: &str, _key_2: &str) -> crate::StubResult<f64> {
    crate::stub(SOURCE, "keyDeclarationLine")
}

/// ```typescript
/// callback_26_51(line)
/// ```
pub fn key_declaration_line_callback_26_51(
    _line_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_26_51")
}

/// ```typescript
/// parseRequirement(value: string): { name: string; constraint: string } | undefined
/// ```
pub fn parse_requirement(_value_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseRequirement")
}

/// ```typescript
/// addDependency(target: Map<string, DirectDependency>, path: string, contents: string, rawName: string, constraint: string, explicitLine?: number): void
/// ```
pub fn add_dependency(
    _target_1: &serde_json::Value,
    _path_2: &str,
    _contents_3: &str,
    _raw_name_4: &str,
    _constraint_5: &str,
    _explicit_line_6: Option<f64>,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addDependency")
}

/// ```typescript
/// addExactPin(resolved: ResolvedVersions, name: string, constraint: string): void
/// ```
pub fn add_exact_pin(
    _resolved_1: &serde_json::Value,
    _name_2: &str,
    _constraint_3: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addExactPin")
}

/// ```typescript
/// addResolved(target: ResolvedVersions, rawName: string, rawVersion: unknown): void
/// ```
pub fn add_resolved(
    _target_1: &serde_json::Value,
    _raw_name_2: &str,
    _raw_version_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addResolved")
}

/// ```typescript
/// parseTomlDocument(contents: string): UnknownRecord | undefined
/// ```
pub fn parse_toml_document(_contents_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseTomlDocument")
}
