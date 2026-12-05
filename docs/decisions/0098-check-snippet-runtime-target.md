# 0098. Report declared runtime targets in snippet checks

Status: accepted

The CLI accepts an optional `--project-file` for one bounded local file relative to the invocation directory. The MCP tool accepts the file's relative path and contents as an optional `project` argument. The snippet and project file are analyzed separately. The MCP server does not read project files.

The existing snippet v1 finding summary records each declared value, project file and line, and whether Ebb's range covers the target. For a removal rule with a single inclusive lower bound, it gives the first removed version. Only explicit Go, Gradle Java toolchain, and C# target framework declarations supply this context. The released JSON schema and guard severity decisions stay compatible.
