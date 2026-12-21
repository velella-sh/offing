# 0113. Retire copied lifecycle data and deprecate duplicate data interfaces

Status: Accepted

Offing now reads lifecycle rules, dates, Action SHAs, CLE schemas, and SBOM inputs from Ebb instead of copying them. Rule pages move to stable Ebb URLs, and the generated local rule pages, EOL pages, OpenAPI file, and static data API are removed.

The published `offing lookup`, `offing recommend`, and `offing check <purl>` commands and the MCP tools `check_dependency`, `recommend_version`, `scan_sbom`, `list_deprecations`, and `explain_deprecation` stay for one compatibility release as thin Ebb-backed wrappers. They print deprecation guidance on stderr or in their tool descriptions; their JSON output and schemas stay unchanged. CI rejects newly introduced lifecycle date tables, imports of Ebb internals, and large data files.
