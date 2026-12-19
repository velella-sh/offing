import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";

const [command, ...prefix] = process.argv.slice(2);
if (!command) throw new Error("Usage: node acc-lifecycle-gates.ts <offing command> [command prefix args...]");

const input = JSON.stringify({
  bomFormat: "CycloneDX",
  specVersion: "1.5",
  components: [{ name: "checkout", purl: "pkg:github/actions/checkout@v4" }],
});
const cases = [
  { label: "ended at the deadline", date: "2026-09-23", flags: ["--fail-on-eol"], rule: "--fail-on-eol" },
  { label: "upcoming at the window edge", date: "2026-09-22", flags: ["--fail-within", "1"], rule: "--fail-within" },
  { label: "outside the window", date: "2026-09-21", flags: ["--fail-on-eol", "--fail-within", "1"] },
  { label: "ended with upcoming-only gate", date: "2026-09-24", flags: ["--fail-within", "1"] },
];

for (const { label, date, flags, rule } of cases) {
  const args = [...prefix, "scan", "--sbom", "-", "--as-of", date, "--format", "json", ...flags];
  const run: import("node:child_process").SpawnSyncReturns<string> = spawnSync(command, args, {
    encoding: "utf8",
    input,
    timeout: 30_000,
  });
  if (run.error) throw run.error;
  assert.equal(run.status, rule ? 1 : 0, `${label}: ${run.stderr}`);
  const report = JSON.parse(run.stdout);
  assert.equal(report.schemaVersion, "offing.scan.v1");
  assert.equal(report.findings.length, 1, "date gates must preserve the complete report");
  assert.deepEqual(
    report.policy.violations.map((violation: { rule: string }) => violation.rule),
    rule ? [rule] : [],
  );
  console.log(`${label}: exit ${run.status}, Ebb data ${report.data.version}`);
}
