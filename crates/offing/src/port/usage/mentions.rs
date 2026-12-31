//! Scaffold for `src/usage/mentions.ts`.

const SOURCE: &str = "src/usage/mentions.ts";

/// ```typescript
/// usageText(name: string, contents: string): string
/// ```
pub fn usage_text(_name_1: &str, _contents_2: &str) -> crate::StubResult<String> {
    crate::stub(SOURCE, "usageText")
}

/// ```typescript
/// callback_29_71([section])
/// ```
pub fn usage_text_callback_29_71(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_29_71")
}

/// ```typescript
/// callback_32_56(script)
/// ```
pub fn usage_text_callback_32_56(
    _script_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_32_56")
}

/// ```typescript
/// mentionPattern(packageName: string, file: string): RegExp
/// ```
pub fn mention_pattern(
    _package_name_1: &str,
    _file_2: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "mentionPattern")
}

/// ```typescript
/// packageMentions(root: string, names: ReadonlySet<string>, fileSystem: ScanFileSystem = nodeFileSystem): Promise<Map<string, Mention[]>>
/// ```
pub fn package_mentions(
    _root_1: &str,
    _names_2: &serde_json::Value,
    _file_system_3: Option<&serde_json::Value>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "packageMentions")
}

/// ```typescript
/// callback_60_62(name)
/// ```
pub fn package_mentions_callback_60_62(
    _name_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_60_62")
}

/// ```typescript
/// callback_64_94()
/// ```
pub fn package_mentions_callback_64_94() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_64_94")
}
