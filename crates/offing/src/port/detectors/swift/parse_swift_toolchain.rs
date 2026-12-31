//! Scaffold for `src/detectors/swift/parse-swift-toolchain.ts`.

const SOURCE: &str = "src/detectors/swift/parse-swift-toolchain.ts";

/// ```typescript
/// parseSinglePin(contents: string): SwiftToolchainDeclaration[]
/// ```
pub fn parse_single_pin(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseSinglePin")
}

/// ```typescript
/// parseSwiftVersion(contents: string): SwiftToolchainDeclaration[]
/// ```
pub fn parse_swift_version(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseSwiftVersion")
}

/// ```typescript
/// parseXcodeVersion(contents: string): SwiftToolchainDeclaration[]
/// ```
pub fn parse_xcode_version(_contents_1: &str) -> crate::StubResult<Vec<serde_json::Value>> {
    crate::stub(SOURCE, "parseXcodeVersion")
}
