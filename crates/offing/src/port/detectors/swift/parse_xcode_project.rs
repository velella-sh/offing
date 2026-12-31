//! Scaffold for `src/detectors/swift/parse-xcode-project.ts`.

const SOURCE: &str = "src/detectors/swift/parse-xcode-project.ts";

/// ```typescript
/// projectObjects(lines: readonly string[]): Map<string, ProjectObject>
/// ```
pub fn project_objects(_lines_1: &[String]) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "projectObjects")
}

/// ```typescript
/// readObjectBody(lines: readonly string[], from: number): { object: ProjectObject; end: number } | undefined
/// ```
pub fn read_object_body(
    _lines_1: &[String],
    _from_2: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "readObjectBody")
}

/// ```typescript
/// addConfigurationItem(object: ProjectObject, line: string): void
/// ```
pub fn add_configuration_item(
    _object_1: &serde_json::Value,
    _line_2: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "addConfigurationItem")
}

/// ```typescript
/// readObjectLine(object: ProjectObject, line: string, lineNumber: number): void
/// ```
pub fn read_object_line(
    _object_1: &serde_json::Value,
    _line_2: &str,
    _line_number_3: f64,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "readObjectLine")
}

/// ```typescript
/// assignField(object: ProjectObject, name: string, value: string): void
/// ```
pub fn assign_field(
    _object_1: &serde_json::Value,
    _name_2: &str,
    _value_3: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "assignField")
}

/// ```typescript
/// parseXcodeProjectIOSDeploymentTargets(contents: string): IOSDeploymentTargetDeclaration[]
/// ```
pub fn parse_xcode_project_ios_deployment_targets(
    _contents_1: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseXcodeProjectIOSDeploymentTargets")
}

/// ```typescript
/// callback_139_28(left, right)
/// ```
pub fn parse_xcode_project_ios_deployment_targets_callback_139_28(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_139_28")
}
