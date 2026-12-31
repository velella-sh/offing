//! Scaffold for `src/mcp/tool-support.ts`.

const SOURCE: &str = "src/mcp/tool-support.ts";

/// ```typescript
/// capped(result: McpToolResult, schema: JsonObject, more: string): McpToolResult
/// ```
pub fn capped(
    _result_1: &serde_json::Value,
    _schema_2: &serde_json::Value,
    _more_3: &str,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "capped")
}

/// ```typescript
/// callback_46_36(part)
/// ```
pub fn capped_callback_46_36(_part_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_46_36")
}

/// ```typescript
/// success(value: object): McpToolResult
/// ```
pub fn success(_value_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "success")
}

/// ```typescript
/// failure(error: unknown): McpToolResult
/// ```
pub fn failure(_error_1: &serde_json::Value) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "failure")
}

/// ```typescript
/// registerMcpTool<Shape extends z.ZodRawShape>(server: McpServer, tools: OffingAgentTools, config: {
///     name: keyof typeof MCP_TOOL_MORE_HINTS;
///     title: string;
///     description: string;
///     inputSchema: z.ZodObject<Shape>;
///     handler: (context: McpToolContext, input: z.infer<z.ZodObject<Shape>>) => Promise<McpToolResult>;
///   }): void
/// ```
pub fn register_mcp_tool(
    _server_1: &serde_json::Value,
    _tools_2: &serde_json::Value,
    _config_3: &serde_json::Value,
) -> crate::StubResult<()> {
    crate::stub(SOURCE, "registerMcpTool")
}

/// ```typescript
/// callback_102_5(input)
/// ```
pub fn register_mcp_tool_callback_102_5(
    _input_1: &serde_json::Value,
) -> crate::StubResult<serde_json::Value> {
    crate::stub(SOURCE, "callback_102_5")
}
