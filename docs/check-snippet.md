---
title: Check a snippet before writing
description: Check proposed code and configuration offline and get evidence-backed lifecycle replacements.
---

# Check a snippet before writing

Use `offing check-snippet` or the MCP tool `check_snippet` to check the proposed contents of one file. Pass the intended repository-relative path and the exact file text. The filename and directory decide which rules apply. For example, give GitHub Actions workflows a path under `.github/workflows/`.

Offing checks the input locally in isolation. Supply a project file explicitly to compare Go, Java, or C# findings against its declared target. Offing does not walk the repository or resolve dependencies, imports, or template values from other files.

## Supported rule kinds

| Kind | Inputs | Examples of findings |
| --- | --- | --- |
| Node.js API usage | JavaScript and TypeScript source files | Deprecated `new Buffer`, removed `crypto.createCipher`, and other usages in Ebb's Node.js registry |
| Python API usage | `.py` files | Removed `imp` imports and deprecated `datetime.utcnow()` calls |
| Kubernetes APIs and Helm references | Kubernetes YAML, Kustomize declarations, and Helm chart metadata | Removed `extensions/v1beta1` Ingress and the old Helm stable repository |
| GitHub Actions references, runtimes and workflow commands | Workflow YAML and action metadata | Old Action versions, expired runner or runtime pins, and `::set-output` |
| Container and CI images | Dockerfiles, Compose, and supported CI configs | End-of-life base and runner images |
| npm and Python dependencies and runtimes | Manifests, supported lockfiles, runtime pins, and CI configuration | Deprecated dependencies and end-of-life Node.js or Python release lines |
| Other language and build dependencies | Standalone files supported by the Android, C and C++, Dart, Deno, .NET, Elixir, Go, Java, PHP, Ruby, Rust, Scala, and Swift detectors | Deprecated packages, unsupported toolchains, and retired build settings |
| Infrastructure and runtimes | Database configs, serverless configs, shell scripts and pins, and Terraform declarations | Deprecated database versions or shell features, retired cloud runtimes, and unsupported provider versions |
| Maintainer CLE declarations | A CLI or MCP snippet contains one file | CLE findings require an installed package and its manifest in the same scan, so this rule kind requires a repository scan |

The [detector reference](DETECTORS.md) lists recognized files for each ecosystem.

Offing parses Node.js and Python usages as code. Comments and string literals do not count as API usage. For module-specific rules, include the relevant import or require in the snippet. Alias resolution is limited to what is visible in the file.

## CLI

With Offing installed, run these examples in a shell:

```sh
printf '%s\n' 'const data = new Buffer(8);' | offing check-snippet --path src/data.ts --json
```

```sh
printf '%s\n' 'from datetime import datetime' 'value = datetime.utcnow()' | offing check-snippet --path timeutil.py
```

```sh
offing check-snippet --path .github/workflows/ci.yml <<'YAML'
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v2
      - run: echo "::set-output name=result::ok"
YAML
```

A successful check exits zero, including when findings are present. Use the JSON output to act on findings programmatically.

To compare a proposed Java import against the project's declared Gradle toolchain, run from the project directory:

```sh
printf '%s\n' 'import jdk.nashorn.api.scripting.NashornScriptEngineFactory;' |
  offing check-snippet --path src/main/java/Demo.java --project-file build.gradle.kts
```

## MCP and JSON output

Call `check_snippet` on an [Offing MCP server](MCP.md) with these arguments:

```json
{
  "path": "deploy/ingress.yaml",
  "content": "apiVersion: extensions/v1beta1\nkind: Ingress\nmetadata: {name: demo}\n"
}
```

The JSON response has `schemaVersion` (`offing.check-snippet.v1`), `path`, `findings` and `message`. Each finding keeps its rule ID, detector, severity, evidence and snippet-relative location and includes these fields:

| Field | Meaning |
| --- | --- |
| `code` | The source line at the finding, trimmed to 240 characters |
| `replacement` | The reviewed replacement from the data, or `null` when the rule supplies none |
| `source` | The first authoritative reference, also included in `sources` |
| `summary` | The rule explanation. With explicit matching project evidence, it includes the declared targets, relative file and line, range comparison, and removal version when Ebb provides a single inclusive lower bound |

A replacement can be a code fragment, a version, or an environment-file name. Review the finding's evidence and any migration guidance before applying it. An empty array means no rule matched.

In MCP, supply the optional `project` object with the project file's relative `path` and exact `content`. The server does not read the file itself.

## Agent hooks

Install or refresh the [edit hooks](HOOKS.md) to check proposed writes in Claude Code, Codex, or Cursor. Findings at or above the hook gate (`medium` by default) block the tool call and include any replacement. The hook checks full writes and edits it can reconstruct from the host's payload. An unreadable source file, an unsupported payload, or an unavailable check lets the tool proceed.

## Go, Java and C# source snippets

The snippet check reports imports and calls covered by the selected Ebb
registry. It uses the grammar for the file extension and reuses it during
the process.

| Language | Recognized source | Example |
| --- | --- | --- |
| Go | Package imports, including aliases and dot imports, and syntactically resolved calls | An import of `io/ioutil` matches the deprecated package rule. An import of `example.org/io/ioutil` identifies a different package. |
| Java | Type, static and wildcard imports, qualified invocations and constructors | An import of `org.apache.log4j.Logger` matches the Log4j-backed binding rule. The same text in a comment has no finding. |
| C# | Namespace, alias, global and static `using` directives, member calls and direct constructions | Constructing `Microsoft.Azure.ServiceBus.QueueClient` matches its lifecycle rule. `Other.ServiceBus.QueueClient` has no finding for that rule. |

For runtime rules, supply `go.mod` for the `go` directive, `build.gradle`
or `build.gradle.kts` for a single literal Java toolchain, or a `.csproj`
file for literal `TargetFramework` or `TargetFrameworks` declarations.
Go's directive is the declared minimum. The bundled Ebb `io/ioutil` rule
identifies deprecation from Go 1.16 and has no removal version. For Nashorn,
the Ebb removal starts at Java 15. For BinaryFormatter, it starts at .NET 9,
so a .NET 8 and .NET 9 multitarget project receives a separate comparison
for each target. These comparisons annotate the finding and preserve the
guard's existing severity decision.

Calls through variables that require type resolution, local shadowing, and
cross-file aliases are outside the syntax check. Project evidence is
limited to the supplied file. Offing does not execute build tools, evaluate
dynamic or conditional settings, infer the JDK from a compiler language
level, or treat .NET Framework and .NET Standard targets as .NET releases.
The `acc-guard-coverage` tests exercise matching and clean cases, as well
as target comparisons, against the installed package.
