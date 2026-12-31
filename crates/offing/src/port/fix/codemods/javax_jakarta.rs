//! Scaffold for `src/fix/codemods/javax-jakarta.ts`.

const SOURCE: &str = "src/fix/codemods/javax-jakarta.ts";

/// ```typescript
/// target(to: string, version: string, managed = true): Target
/// ```
pub fn target(
    _to_1: &str,
    _version_2: &str,
    _managed_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "target")
}

/// ```typescript
/// walk(root: string, directory: string, found: string[]): Promise<void>
/// ```
pub fn walk(_root_1: &str, _directory_2: &str, _found_3: &[String]) -> crate::StubResult<()> {
    crate::stub(SOURCE, "walk")
}

/// ```typescript
/// callback_59_75()
/// ```
pub fn walk_callback_59_75() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_59_75")
}

/// ```typescript
/// list(project: Project, path: string, line: number, reason: string): void
/// ```
pub fn list(
    _project_1: &serde_json::Value,
    _path_2: &str,
    _line_3: f64,
    _reason_4: &str,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "list")
}

/// ```typescript
/// pomBootVersions(contents: string): string[]
/// ```
pub fn pom_boot_versions(_contents_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "pomBootVersions")
}

/// ```typescript
/// callback_77_27(element)
/// ```
pub fn pom_boot_versions_callback_77_27(
    _element_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_77_27")
}

/// ```typescript
/// gradleBootVersions(contents: string): string[]
/// ```
pub fn gradle_boot_versions(_contents_1: &str) -> crate::StubResult<Vec<String>> {
    crate::stub(SOURCE, "gradleBootVersions")
}

/// ```typescript
/// callback_88_46(match)
/// ```
pub fn gradle_boot_versions_callback_88_46(
    _ts_match_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_88_46")
}

/// ```typescript
/// bootMajors(project: Project): Promise<number[]>
/// ```
pub fn boot_majors(_project_1: &serde_json::Value) -> crate::StubResult<Vec<f64>> {
    crate::stub(SOURCE, "bootMajors")
}

/// ```typescript
/// callback_93_43(file)
/// ```
pub fn boot_majors_callback_93_43(
    _file_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_93_43")
}

/// ```typescript
/// callback_98_33(version)
/// ```
pub fn boot_majors_callback_98_33(
    _version_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_98_33")
}

/// ```typescript
/// onLine(text: string, line: number, from: string, to: string): Edit | undefined
/// ```
pub fn on_line(
    _text_1: &str,
    _line_2: f64,
    _from_3: &str,
    _to_4: &str,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "onLine")
}

/// ```typescript
/// pomDependency(project: Project, text: string, dependency: XmlElement): Edit[] | string | undefined
/// ```
pub fn pom_dependency(
    _project_1: &serde_json::Value,
    _text_2: &str,
    _dependency_3: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "pomDependency")
}

/// ```typescript
/// callback_129_33(edit): edit is Edit
/// ```
pub fn pom_dependency_callback_129_33(_edit_1: &serde_json::Value) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "callback_129_33")
}

/// ```typescript
/// elements(element: XmlElement): Generator<XmlElement>
/// ```
pub fn elements(_element_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "elements")
}

/// ```typescript
/// pomEdits(project: Project, path: string, text: string): Edit[]
/// ```
pub fn pom_edits(
    _project_1: &serde_json::Value,
    _path_2: &str,
    _text_3: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "pomEdits")
}

/// ```typescript
/// gradleEdits(project: Project, path: string, text: string): Edit[]
/// ```
pub fn gradle_edits(
    _project_1: &serde_json::Value,
    _path_2: &str,
    _text_3: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "gradleEdits")
}

/// ```typescript
/// qualified(token: Node): Node
/// ```
pub fn qualified(_token_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "qualified")
}

/// ```typescript
/// javaName(project: Project, path: string, token: Node): Edit | undefined
/// ```
pub fn java_name(
    _project_1: &serde_json::Value,
    _path_2: &str,
    _token_3: &serde_json::Value,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "javaName")
}

/// ```typescript
/// javaEdits(project: Project, path: string, text: string): Promise<Edit[]>
/// ```
pub fn java_edits(
    _project_1: &serde_json::Value,
    _path_2: &str,
    _text_3: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "javaEdits")
}

/// ```typescript
/// kotlinEdits(project: Project, path: string, text: string): Edit[]
/// ```
pub fn kotlin_edits(
    _project_1: &serde_json::Value,
    _path_2: &str,
    _text_3: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "kotlinEdits")
}

/// ```typescript
/// editsFor(project: Project, path: string, text: string): Promise<Edit[]>
/// ```
pub fn edits_for(
    _project_1: &serde_json::Value,
    _path_2: &str,
    _text_3: &str,
) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "editsFor")
}

/// ```typescript
/// listResource(project: Project, path: string): Promise<void>
/// ```
pub fn list_resource(_project_1: &serde_json::Value, _path_2: &str) -> crate::StubResult<()> {
    crate::stub(SOURCE, "listResource")
}

/// ```typescript
/// callback_253_50(text)
/// ```
pub fn list_resource_callback_253_50(
    _text_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_253_50")
}

/// ```typescript
/// planProject(project: Project): Promise<FilePatch[]>
/// ```
pub fn plan_project(
    _project_1: &serde_json::Value,
) -> crate::StubResult<Vec<crate::types::FilePatch>> {
    crate::stub(SOURCE, "planProject")
}

/// ```typescript
/// plan(result, refuse)
/// ```
pub fn plan(
    _result_1: &serde_json::Value,
    _refuse_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "plan")
}

/// ```typescript
/// callback_285_60(left, right)
/// ```
pub fn plan_callback_285_60(
    _left_1: &serde_json::Value,
    _right_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_285_60")
}

/// ```typescript
/// callback_287_22(major)
/// ```
pub fn plan_callback_287_22(_major_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_287_22")
}

/// ```typescript
/// callback_288_21(major)
/// ```
pub fn plan_callback_288_21(_major_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_288_21")
}

/// ```typescript
/// callback_291_28(file)
/// ```
pub fn plan_callback_291_28(_file_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_291_28")
}
