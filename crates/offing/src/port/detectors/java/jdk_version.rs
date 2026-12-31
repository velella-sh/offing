//! Scaffold for `src/detectors/java/jdk-version.ts`.

const SOURCE: &str = "src/detectors/java/jdk-version.ts";

/// ```typescript
/// parseJdkVersion(text: string): JdkVersion | undefined
/// ```
pub fn parse_jdk_version(_text_1: &str) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "parseJdkVersion")
}

/// ```typescript
/// isDynamicVersion(text: string): boolean
/// ```
pub fn is_dynamic_version(_text_1: &str) -> crate::StubResult<bool> {
    crate::stub(SOURCE, "isDynamicVersion")
}

/// ```typescript
/// jdkRuleVersion(major: number): string
/// ```
pub fn jdk_rule_version(_major_1: f64) -> crate::StubResult<String> {
    crate::stub(SOURCE, "jdkRuleVersion")
}

/// ```typescript
/// jdkDeclaration(role: JdkRole, text: string, line: number): JdkDeclaration | DynamicJdkDeclaration | undefined
/// ```
pub fn jdk_declaration(
    _role_1: &serde_json::Value,
    _text_2: &str,
    _line_3: f64,
) -> crate::StubResult<Option<serde_json::Value>> {
    crate::stub(SOURCE, "jdkDeclaration")
}
