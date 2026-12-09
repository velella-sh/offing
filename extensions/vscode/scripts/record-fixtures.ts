import { execFileSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import process from "node:process";

// Records real `offing scan --json` output for the diagnostics mapping test.
// Build the CLI first, then run this from the repository root:
//   npm run build
//   node extensions/vscode/scripts/record-fixtures.ts
// Only the machine-specific `root` field is normalized; findings, severities,
// locations, and sources are exactly what the CLI printed.

const extensionRoot = resolve(dirname(resolve(process.argv[1] ?? "")), "..");
const repositoryRoot = resolve(extensionRoot, "..", "..");
const fixture = "tests/fixtures/dotnet/positive";
const output = resolve(extensionRoot, "src", "test", "fixtures", "dotnet-positive.json");

const stdout = execFileSync(
  process.execPath,
  ["dist/src/cli.js", "scan", fixture, "--json"],
  { cwd: repositoryRoot, encoding: "utf8", maxBuffer: 20 * 1024 * 1024 },
);

const scan = JSON.parse(stdout) as { root: string; findings: unknown[] };
scan.root = ".";

mkdirSync(dirname(output), { recursive: true });
writeFileSync(output, `${JSON.stringify(scan, null, 2)}\n`);
console.log(`${output}: ${scan.findings.length} findings`);
