# 0098. Report declared runtime targets in snippet checks

Status: accepted

The CLI accepts an optional `--project-file` for one bounded local file relative to the invocation directory. The MCP tool accepts the file's relative path and contents as an optional `project` argument. The snippet and project file are analyzed separately. The MCP server does not read project files.

The snippet v1 finding may include `runtime.targets`. Each target records its declared value, matching version, project file and line, and whether it is covered by the rule's Ebb range. `runtime.removalVersion` appears when a removal rule supplies a single inclusive lower bound. Only explicit Go, Gradle Java toolchain, and C# target framework declarations can supply this context. Existing calls, findings, and guard severity decisions stay compatible.
