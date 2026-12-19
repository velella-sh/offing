// Replay the same cases against a built Action, installed CLI, or Docker entrypoint.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const [adapter, target] = process.argv.slice(2);
assert.ok(
  ["action", "cli", "docker"].includes(adapter ?? "") && target,
  "Usage: acc-ci-contract.ts <action|cli|docker> <bundle|bin|image>",
);
const scratch = mkdtempSync(join(realpathSync(tmpdir()), "offing-ci-contract-"));
const fixture = join(scratch, "fixture");

interface Scenario {
  name: string;
  status: number;
  cli: string[];
  action: Record<string, string>;
  pin?: string;
}

function runScenario(scenario: Scenario, output: string, target: string) {
  const pin = scenario.pin ?? "bundled";
  const cliArgs = ["scan", "--json", ...scenario.cli];
  if (adapter === "action") {
    return spawnSync(process.execPath, [resolve(target)], {
      cwd: fixture,
      env: {
        PATH: process.env.PATH,
        HOME: scratch,
        OFFING_DATA_VERSION: pin,
        GITHUB_WORKSPACE: fixture,
        INPUT_PATH: fixture,
        RUNNER_TEMP: output,
        ...scenario.action,
      },
      encoding: "utf8",
    });
  }
  if (adapter === "docker") {
    assert.ok(process.getuid && process.getgid);
    const options = [
      "run",
      "--rm",
      "--network",
      "none",
      "--read-only",
      "--user",
      `${process.getuid()}:${process.getgid()}`,
      "--volume",
      `${scratch}:${scratch}`,
      "--workdir",
      fixture,
      "--env",
      `OFFING_DATA_VERSION=${pin}`,
      "--env",
      `HOME=${scratch}`,
    ];
    return spawnSync("docker", [...options, target, ...cliArgs], { encoding: "utf8" });
  }
  return spawnSync(resolve(target), cliArgs, {
    cwd: fixture,
    env: { ...process.env, HOME: scratch, OFFING_DATA_VERSION: pin },
    encoding: "utf8",
  });
}

try {
  mkdirSync(join(fixture, ".github/workflows"), { recursive: true });
  writeFileSync(
    join(fixture, ".github/workflows/ci.yml"),
    "jobs:\n  test:\n    steps:\n      - uses: actions/checkout@v4\n",
  );
  writeFileSync(join(fixture, "bad.json"), "{");
  mkdirSync(join(fixture, "OFFING_STATUS.md"));
  const blockedOutput = join(scratch, "blocked");
  writeFileSync(blockedOutput, "not a directory");
  const cases: Scenario[] = [
    { name: "report-only default", status: 0, cli: [], action: {} },
    { name: "severity gate", status: 1, cli: ["--fail-on", "high"], action: { "INPUT_FAIL-ON-SEVERITY": "high" } },
    { name: "invalid gate", status: 2, cli: ["--fail-within", "invalid"], action: { "INPUT_FAIL-WITHIN": "invalid" } },
    { name: "unavailable data", status: 3, cli: [], action: {}, pin: "2099.12.31" },
    { name: "invalid SBOM", status: 4, cli: ["--sbom", join(fixture, "bad.json")], action: { INPUT_SBOM: "bad.json" } },
    { name: "output I/O failure", status: 5, cli: ["--write-status"], action: { RUNNER_TEMP: blockedOutput } },
  ];

  for (const [index, scenario] of cases.entries()) {
    const output = join(scratch, `output-${index}`);
    const result = runScenario(scenario, output, target);
    assert.ifError(result.error);
    assert.equal(result.status, scenario.status, `${scenario.name}: ${result.stdout}\n${result.stderr}`);
    if (scenario.status <= 1) {
      const report = JSON.parse(
        adapter === "action" ? readFileSync(join(output, "offing-report.json"), "utf8") : result.stdout,
      );
      assert.ok(
        report.findings.some(({ ruleId }: { ruleId: string }) => ruleId === "github-actions.checkout.node20"),
        JSON.stringify(report.findings),
      );
      console.log(`${adapter}: ${scenario.name} → ${result.status}; Ebb data ${report.data.version}`);
    } else {
      console.log(`${adapter}: ${scenario.name} → ${result.status}`);
    }
  }
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
