//! Scaffold for `src/mcp.ts`.

const SOURCE: &str = "src/mcp.ts";

/// ```typescript
/// findingUri(key: string, id: string)
/// ```
pub fn finding_uri(_key_1: &str, _id_2: &str) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "findingUri")
}

/// ```typescript
/// registerRuleResource(server: McpServer): void
/// ```
pub fn register_rule_resource(_server_1: &serde_json::Value) -> crate::StubResult<()> {
    crate::stub(SOURCE, "registerRuleResource")
}

/// ```typescript
/// list()
/// ```
pub fn register_rule_resource_list() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "list")
}

/// ```typescript
/// callback_23_47(rule)
/// ```
pub fn register_rule_resource_list_callback_23_47(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_23_47")
}

/// ```typescript
/// id(value)
/// ```
pub fn register_rule_resource_id(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "id")
}

/// ```typescript
/// callback_32_57(rule)
/// ```
pub fn register_rule_resource_id_callback_32_57(
    _rule_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_32_57")
}

/// ```typescript
/// callback_32_83(id)
/// ```
pub fn register_rule_resource_id_callback_32_83(
    _id_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_32_83")
}

/// ```typescript
/// callback_41_5(uri, variables)
/// ```
pub fn register_rule_resource_callback_41_5(
    _uri_1: &serde_json::Value,
    _variables_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_41_5")
}

/// ```typescript
/// callback_43_48(candidate)
/// ```
pub fn register_rule_resource_callback_41_5_callback_43_48(
    _candidate_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_43_48")
}

/// ```typescript
/// registerFindingResource(server: McpServer, tools: OffingAgentTools): void
/// ```
pub fn register_finding_resource(
    _server_1: &serde_json::Value,
    _tools_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "registerFindingResource")
}

/// ```typescript
/// list()
/// ```
pub fn register_finding_resource_list() -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "list")
}

/// ```typescript
/// callback_59_49({ repositoryKey, repositoryRoot, finding })
/// ```
pub fn register_finding_resource_list_callback_59_49(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_59_49")
}

/// ```typescript
/// callback_74_5(uri, variables)
/// ```
pub fn register_finding_resource_callback_74_5(
    _uri_1: &serde_json::Value,
    _variables_2: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_74_5")
}

/// ```typescript
/// one(value: string | string[] | undefined)
/// ```
pub fn register_finding_resource_callback_74_5_one(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "one")
}

/// ```typescript
/// registerMigratePrompt(server: McpServer, tools: OffingAgentTools): void
/// ```
pub fn register_migrate_prompt(
    _server_1: &serde_json::Value,
    _tools_2: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "registerMigratePrompt")
}

/// ```typescript
/// callback_103_11(value)
/// ```
pub fn register_migrate_prompt_callback_103_11(
    _value_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_103_11")
}

/// ```typescript
/// callback_106_20(entry)
/// ```
pub fn register_migrate_prompt_callback_103_11_callback_106_20(
    _entry_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_106_20")
}

/// ```typescript
/// callback_107_23(id)
/// ```
pub fn register_migrate_prompt_callback_103_11_callback_107_23(
    _id_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_107_23")
}

/// ```typescript
/// callback_116_5({ finding_id, repository_path })
/// ```
pub fn register_migrate_prompt_callback_116_5(
    _binding_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_116_5")
}

/// ```typescript
/// createOffingMcpServer(tools = new OffingAgentTools(), initialStack?: string): McpServer
/// ```
pub fn create_offing_mcp_server(
    _tools_1: Option<&serde_json::Value>,
    _initial_stack_2: Option<&str>,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "createOffingMcpServer")
}

pub mod limit;

pub mod output_schema;

pub mod registry;

pub mod tool_names;

pub mod tool_support;

pub mod tools;
