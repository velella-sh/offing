# 0097. Use Ebb's Go, Java and C# usage rules in snippet checks

Status: Accepted

Use the selected Ebb registry for lifecycle evidence and the existing
syntax frontends for snippet-relative import and call locations. Match calls
only when their syntax identifies the full module and target. Report the
existing finding shape and cite the source from the matching rule.

The check examines one file. It has no project type information or target
runtime, so it leaves variable receivers without a syntactically resolved
type outside the matching path. Repository scans and the Action's supported
review paths keep their existing behavior.
