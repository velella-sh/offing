import assert from "node:assert/strict";
import { mkdtemp, mkdir, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";

import type { DataInfo, Finding, ScanResult, Severity } from "../src/domain.js";
import { createBaseline } from "../src/baseline.js";
import { runGitHubAction } from "../src/github-action/run.js";
import { renderSarif, renderText } from "../src/reporters.js";
import { runCli } from "./cli-runner.js";

function finding(ruleId: string, path: string, line: number | undefined, severity: Severity = "high"): Finding {
  return {
    id: `${ruleId}:${path}:${line ?? ""}`,
    ruleId,
    detector: ruleId.split(".")[0]!,
    title: `Title of ${ruleId}`,
    summary: `Summary at ${path}`,
    severity,
    confidence: "exact",
    location: line === undefined ? { path } : { path, line },
    sources: [{ title: "Source", url: "https://example.com/source" }],
  };
}

const scan = (findings: Finding[]): ScanResult => ({
  schemaVersion: "offing.scan.v1",
  root: "/machine/specific/root",
  scannedAt: "2026-10-16T00:00:00.000Z",
  findings,
  diagnostics: [],
});

test("a scan without findings is one empty run", () => {
  const sarif = JSON.parse(renderSarif(scan([])));
  assert.equal(sarif.version, "2.1.0");
  assert.equal(sarif.runs.length, 1);
  assert.equal(sarif.runs[0].tool.driver.name, "Offing");
  assert.deepEqual(sarif.runs[0].tool.driver.rules, []);
  assert.deepEqual(sarif.runs[0].results, []);
});

test("every finding becomes one result with an exact location, a rule index, and a stable fingerprint", () => {
  const sarif = JSON.parse(
    renderSarif(
      scan([
        finding("npm.package.request.deprecated", "package.json", 12, "high"),
        finding("github-actions.checkout.node20", ".github/workflows/ci.yml", 7, "medium"),
        finding("github-actions.checkout.node20", ".github/workflows/ci.yml", 30, "low"),
      ]),
    ),
  );
  const run = sarif.runs[0];
  assert.deepEqual(
    run.tool.driver.rules.map((rule: { id: string }) => rule.id),
    ["github-actions.checkout.node20", "npm.package.request.deprecated"],
  );
  assert.equal(run.results.length, 3);
  assert.deepEqual(
    run.results.map(
      (result: {
        ruleIndex: number;
        level: string;
        locations: { physicalLocation: { artifactLocation: { uri: string }; region: { startLine: number } } }[];
      }) => [
        result.ruleIndex,
        result.level,
        result.locations[0]!.physicalLocation.artifactLocation.uri,
        result.locations[0]!.physicalLocation.region.startLine,
      ],
    ),
    [
      [0, "warning", ".github/workflows/ci.yml", 7],
      [0, "note", ".github/workflows/ci.yml", 30],
      [1, "error", "package.json", 12],
    ],
  );
  assert.equal(
    run.results[0].partialFingerprints["offingFindingId/v1"],
    "github-actions.checkout.node20:.github/workflows/ci.yml:7",
  );
  assert.equal(run.results[0].locations[0].physicalLocation.artifactLocation.uriBaseId, "%SRCROOT%");
});

test("SARIF fingerprints survive repeat scans and lifecycle data updates", () => {
  const original = finding("npm.package.request.deprecated", "package.json", 12);
  const data: DataInfo = {
    source: "bundled",
    version: "2026.10.16",
    createdAt: null,
    reviewedThrough: "2026-10-16",
    ageDays: 0,
    stale: false,
  };
  const before = { ...scan([original]), data };
  const after: ScanResult = {
    ...before,
    scannedAt: "2026-10-23T00:00:00.000Z",
    data: { ...data, version: "2026.10.23", reviewedThrough: "2026-10-23" },
    findings: [
      {
        ...original,
        severity: "medium",
        deadline: "2027-01-01",
        replacement: "Native fetch",
        sources: [
          {
            title: "Updated source",
            url: "https://example.com/updated-source",
          },
        ],
      },
    ],
  };

  const run = (result: ScanResult) => JSON.parse(renderSarif(result)).runs[0];
  const baseline = run(before);
  const repeated = run({ ...before, scannedAt: "2026-10-17T00:00:00.000Z" });
  const updated = run(after);
  assert.notEqual(updated.properties.offingData.version, baseline.properties.offingData.version);
  assert.notDeepEqual(updated.results[0].properties.offingLifecycle, baseline.results[0].properties.offingLifecycle);
  const expectedFingerprint = { "offingFindingId/v1": original.id };
  assert.deepEqual(baseline.results[0].partialFingerprints, expectedFingerprint);
  assert.deepEqual(repeated.results[0].partialFingerprints, expectedFingerprint);
  assert.deepEqual(updated.results[0].partialFingerprints, expectedFingerprint);
});

test("severity maps to SARIF levels", () => {
  const levels = (["critical", "high", "medium", "low", "info"] as const).map((severity) => {
    const sarif = JSON.parse(
      renderSarif(scan([finding("npm.package.request.deprecated", "package.json", 1, severity)])),
    );
    const { tool, results } = sarif.runs[0];
    assert.equal(tool.driver.rules[0].properties["security-severity"], results[0].properties["security-severity"]);
    return [results[0].level, results[0].properties["security-severity"]];
  });
  assert.deepEqual(levels, [
    ["error", "9.0"],
    ["error", "7.0"],
    ["warning", "4.0"],
    ["note", "1.0"],
    ["note", "0.0"],
  ]);
});

test("scan and Action SARIF preserve accepted findings while leaving gates and JSON unchanged", async (t) => {
  const root = await mkdtemp(join(tmpdir(), "offing-sarif-suppressions-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  await writeFile(join(root, "package.json"), '{"dependencies":{"request":"2.88.2"}}');
  await writeFile(join(root, ".nvmrc"), "18\n");
  const today = "2026-12-16";
  const args = ["scan", root, "--today", today];
  const original = JSON.parse((await runCli([...args, "--json"])).stdout) as ScanResult;
  const accepted = original.findings.filter(({ location }) => location.path === "package.json");
  assert.ok(accepted.length);
  const baselinePath = join(root, "baseline.json");
  await writeFile(baselinePath, JSON.stringify(createBaseline({ ...original, findings: accepted })));
  await writeFile(
    join(root, ".offing.json"),
    JSON.stringify({
      policy: {
        rules: [{ id: "node", path: ".nvmrc" }],
        exceptions: [{ path: ".nvmrc", reason: "Synthetic policy exception", expires: today }],
      },
    }),
  );
  const result = await runCli([...args, "--baseline", baselinePath, "--format", "sarif"]);
  assert.equal(result.code, 0, result.stderr);
  const run = JSON.parse(result.stdout).runs[0];
  assert.equal(run.automationDetails.id, "offing/");
  assert.equal(run.properties.offingSarifProfile, "offing.sarif.v1");
  const suppressions = (log: typeof run) =>
    Object.fromEntries(
      log.results.map(
        (item: {
          locations: { physicalLocation: { artifactLocation: { uri: string } } }[];
          suppressions: { kind: string; status: string; justification: string }[];
        }) => [item.locations[0]?.physicalLocation.artifactLocation.uri, item.suppressions],
      ),
    );
  const expected = {
    ".nvmrc": [{ kind: "external", status: "accepted", justification: "Offing policy exception" }],
    "package.json": [{ kind: "external", status: "accepted", justification: "Offing baseline" }],
  };
  assert.deepEqual(suppressions(run), expected);
  const sarifPath = join(root, "action.sarif");
  const options = {
    root,
    reportPath: join(root, "action.json"),
    sarifPath,
    baselinePath,
    today,
    failOnSeverity: "none" as const,
    uploadSarif: true,
  };
  const action = await runGitHubAction(options);
  const actionRun = JSON.parse(await readFile(sarifPath, "utf8")).runs[0];
  assert.deepEqual(suppressions(actionRun), expected);
  assert.ok(action.sarifUploadPath);
  const uploadRun = JSON.parse(await readFile(action.sarifUploadPath, "utf8")).runs[0];
  assert.deepEqual(uploadRun.results, []);
  assert.equal(uploadRun.automationDetails.id, actionRun.automationDetails.id);
  assert.equal(action.failed, false);
  assert.deepEqual(
    action.result.findings.map(({ location }) => location.path),
    [".nvmrc"],
  );
  assert.deepEqual(action.result.policy?.violations, []);
  await runGitHubAction({ ...options, paths: [root] });
  const pathsRun = JSON.parse(await readFile(sarifPath, "utf8")).runs[0];
  assert.match(pathsRun.automationDetails.id, /^offing-paths-[a-f0-9]{16}\/$/);
  assert.deepEqual(suppressions(pathsRun), expected);
  const expired = await runGitHubAction({ ...options, today: "2026-12-17" });
  assert.equal(expired.failed, true);
  const expiredRun = JSON.parse(await readFile(sarifPath, "utf8")).runs[0];
  assert.equal(suppressions(expiredRun)[".nvmrc"], undefined);
  const expiredUpload = JSON.parse(await readFile(action.sarifUploadPath, "utf8")).runs[0];
  assert.deepEqual(suppressions(expiredUpload), { ".nvmrc": undefined });
});

test("an effort estimate is carried in the result properties and the text report", () => {
  const base = finding("a.rule", "a.txt", 1, "high");
  const effort = {
    lowHours: 1,
    likelyHours: 2,
    highHours: 4,
    affectedFiles: 1,
    reasons: [{ factor: "codemod" as const, detail: "no codemod" }],
    methodUrl: "https://velella.sh/offing/EFFORT/",
  };
  const properties = (input: Finding) =>
    JSON.parse(renderSarif(scan([input]))).runs[0].results[0].properties as Record<string, unknown>;
  assert.deepEqual(properties({ ...base, effort }).offingEffort, effort);
  assert.equal("offingEffort" in properties(base), false);
  assert.match(renderText(scan([{ ...base, effort }])), /Effort: 1 to 4 hours, likely 2\n {2}because: no codemod/);
  assert.doesNotMatch(renderText(scan([base])), /Effort:/);
});

test("a finding without a line has no region", () => {
  const sarif = JSON.parse(renderSarif(scan([finding("python.runtime.eol", ".python-version", undefined)])));
  assert.equal("region" in sarif.runs[0].results[0].locations[0].physicalLocation, false);
});

test("the output does not depend on input order and contains nothing machine-specific", () => {
  const findings = [
    finding("npm.package.request.deprecated", "package.json", 12),
    finding("github-actions.checkout.node20", ".github/workflows/ci.yml", 7),
    finding("github-actions.setup-node.node20", ".github/workflows/ci.yml", 9),
  ];
  const forward = renderSarif(scan(findings));
  assert.equal(renderSarif(scan([...findings].reverse())), forward);
  assert.equal(forward.includes("/machine/specific/root"), false);
  assert.equal(forward.includes("2026-10-16"), false);
});

test("scan --format sarif prints SARIF, and unknown formats are rejected", async () => {
  const root = await mkdtemp(join(tmpdir(), "offing-sarif-"));
  try {
    await mkdir(join(root, ".github", "workflows"), { recursive: true });
    await writeFile(
      join(root, ".github", "workflows", "ci.yml"),
      "jobs:\n  a:\n    steps:\n      - uses: actions/checkout@v3\n",
    );
    const { stdout } = await runCli(["scan", root, "--format", "sarif"]);
    const sarif = JSON.parse(stdout);
    assert.equal(sarif.runs[0].results[0].ruleId, "github-actions.checkout.node20");
    assert.equal(
      sarif.runs[0].results[0].locations[0].physicalLocation.artifactLocation.uri,
      ".github/workflows/ci.yml",
    );

    const unknown = await runCli(["scan", root, "--format", "xml"]);
    assert.equal(unknown.code, 2);
    assert.match(unknown.stderr, /Unknown format/);
    const explain = await runCli(["explain", "x", root, "--format", "sarif"]);
    assert.equal(explain.code, 2);
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test("rule help carries the replacement, deadline, migration steps, verification, and sources", async () => {
  const input = JSON.parse(await readFile(resolve("tests/fixtures/sarif-scan.json"), "utf8")) as ScanResult;
  const sarif = JSON.parse(renderSarif(input));
  const rule = sarif.runs[0].tool.driver.rules.find(
    (candidate: { id: string }) => candidate.id === "npm.package.request.deprecated",
  );
  assert.match(rule.help.text, /Replacement: Native fetch or a maintained HTTP client/);
  assert.match(rule.help.text, /Deadline: 2020-02-11/);
  assert.match(rule.help.text, /1\. Rewrite request usages: Translate each reported import/);
  assert.match(rule.help.text, /- npm run test --if-present \(Run the repository tests when defined\.\)/);
  assert.match(rule.help.text, /- request package deprecation notice: https:\/\/www\.npmjs\.com\/package\/request/);
  assert.match(rule.help.markdown, /\*\*Replacement:\*\* Native fetch/);
  assert.match(
    rule.help.markdown,
    /- \[request package deprecation notice\]\(https:\/\/www\.npmjs\.com\/package\/request\)/,
  );
  assert.equal(rule.helpUri, "https://www.npmjs.com/package/request");
});

test("a rule without migration steps or sources still has help, and no help URI", async () => {
  const input = JSON.parse(await readFile(resolve("tests/fixtures/sarif-scan.json"), "utf8")) as ScanResult;
  const sarif = JSON.parse(renderSarif(input));
  const rule = sarif.runs[0].tool.driver.rules.find(
    (candidate: { id: string }) => candidate.id === "github-actions.checkout.node20",
  );
  assert.equal(rule.help.text, "Unsupported actions/checkout runtime");
  assert.equal("helpUri" in rule, false);
});

test("empty migration arrays do not add help headings", async () => {
  const input = JSON.parse(await readFile(resolve("tests/fixtures/sarif-scan.json"), "utf8")) as ScanResult;
  const original = input.findings.find((item) => item.migration);
  assert.ok(original?.migration);
  const sarif = JSON.parse(
    renderSarif(scan([{ ...original, migration: { ...original.migration, steps: [], verification: [] } }])),
  );
  const { help } = sarif.runs[0].tool.driver.rules[0];
  assert.doesNotMatch(help.text, /Migration:|Verify:/);
  assert.doesNotMatch(help.markdown, /\*\*(?:Migration|Verify)\*\*/);
});

test("the SARIF for the sample scan matches its snapshot", async () => {
  const input = JSON.parse(await readFile(resolve("tests/fixtures/sarif-scan.json"), "utf8")) as ScanResult;
  const expected = await readFile(resolve("tests/fixtures/sarif-scan.expected.json"), "utf8");
  assert.equal(`${renderSarif(input)}\n`, expected);
});

async function sarifValidator() {
  const { Ajv } = await import("ajv");
  const schema = JSON.parse(await readFile(resolve("schemas/vendor/sarif-2.1.0.json"), "utf8")) as Record<
    string,
    unknown
  >;
  // The official schema is draft-04; Ajv's draft-07 mode rejects its top-level `id`, so drop that one keyword in memory.
  delete schema.id;
  return new Ajv({ strict: false, validateSchema: false, allErrors: true }).compile(schema);
}

test("the vendored SARIF schema is the published file", async () => {
  const { createHash } = await import("node:crypto");
  const text = await readFile(resolve("schemas/vendor/sarif-2.1.0.json"));
  const readme = await readFile(resolve("schemas/vendor/README.md"), "utf8");
  assert.ok(
    readme.includes(createHash("sha256").update(text).digest("hex")),
    "schemas/vendor/README.md must record the file's SHA-256",
  );
});

test("SARIF output validates against the official 2.1.0 schema", async () => {
  const validate = await sarifValidator();
  const sample = JSON.parse(await readFile(resolve("tests/fixtures/sarif-scan.json"), "utf8")) as ScanResult;
  const cases: Record<string, ScanResult> = {
    "no findings": scan([]),
    "one finding without a line": scan([finding("python.runtime.eol", ".python-version", undefined, "info")]),
    "many severities": scan(
      (["critical", "high", "medium", "low", "info"] as const).map((severity, index) =>
        finding(`npm.package.p${index}.deprecated`, "package.json", index + 1, severity),
      ),
    ),
    "sample with help": sample,
  };
  for (const [name, result] of Object.entries(cases)) {
    const sarif = JSON.parse(renderSarif(result));
    assert.equal(validate(sarif), true, `${name}: ${JSON.stringify(validate.errors?.slice(0, 3))}`);
  }
});

test("the schema check actually rejects invalid SARIF", async () => {
  const validate = await sarifValidator();
  const sarif = JSON.parse(renderSarif(scan([finding("npm.package.request.deprecated", "package.json", 3)])));
  sarif.runs[0].results[0].level = "bogus";
  assert.equal(validate(sarif), false);
  const wrongVersion = JSON.parse(renderSarif(scan([])));
  wrongVersion.version = "2.0.0";
  assert.equal(validate(wrongVersion), false);
});

test("docs/GITHUB_ACTION.md documents every SARIF field the reporter writes", async () => {
  const docs = await readFile(resolve("docs/GITHUB_ACTION.md"), "utf8");
  const sarif = JSON.parse(await readFile(resolve("tests/fixtures/sarif-scan.expected.json"), "utf8")) as {
    runs: Array<{
      tool: { driver: Record<string, unknown> & { rules: Array<Record<string, unknown>> } };
      results: Array<Record<string, unknown>>;
    }>;
  };
  const run = sarif.runs[0]!;
  for (const key of ["name", "version"]) assert.ok(key in run.tool.driver, key);
  const mapping = docs.slice(docs.indexOf("| SARIF | Offing |"));
  const documented = (key: string) => new RegExp(`\\b${key}\\b`).test(mapping);
  for (const key of Object.keys(run.tool.driver.rules[0]!))
    assert.ok(documented(key), `rule field ${key} is not documented`);
  for (const key of Object.keys(run.results[0]!)) assert.ok(documented(key), `result field ${key} is not documented`);
  assert.ok(docs.includes("offingFindingId/v1"));
  assert.ok(docs.includes("--format sarif"));
});
