import { parseRegistry } from "../src/parse-registry.js";
import assert from "node:assert/strict";
import { mkdtemp, mkdir, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { after, test } from "node:test";

import { getActiveDataSync } from "@velella/ebb/data";
import { versContains } from "@velella/ebb/purl";
import { validateRegistryV2 } from "@velella/ebb/registry";
import type { RegistryV2Rule } from "@velella/ebb/registry";

import { actionRuleIndex, GitHubActionsDetector, matchingActionRule } from "../src/detectors/github-actions.js";
import { runnerRuleIndex } from "../src/detectors/github-actions-runners.js";
import { loadDataFile } from "../src/ebb-data.js";

const temporaryRoots: string[] = [];

test("matches artifact service and runtime ranges for the same action without conflating them", () => {
  const rule = (id: string, vers: string, deadline: string): RegistryV2Rule => ({
    id,
    purl: "pkg:github/actions/upload-artifact",
    ecosystem: "github-actions",
    vers,
    event: "end-of-support",
    title: "Artifact actions",
    summary: "Fixture with separate service and runtime cutoffs.",
    severity: "high",
    deadline,
    sources: [],
    provenance: { observedAt: "2026-11-15", reviewedAt: "2026-11-15", reviewer: "test", method: "manual" },
  });
  const service = rule("github-actions.upload-artifact.retired", "vers:semver/>=3.0.0|<4.0.0", "2025-01-30");
  const runtime = rule("github-actions.upload-artifact.node20", "vers:semver/>=4.0.0|<6.0.0", "2026-09-23");
  const byAction = actionRuleIndex([service, runtime]).get("actions/upload-artifact") ?? [];
  assert.equal(matchingActionRule(byAction, "v3")?.deadline, "2025-01-30");
  assert.equal(matchingActionRule(byAction, "v5.0.0")?.deadline, "2026-09-23");
  assert.equal(matchingActionRule(byAction, "v6"), undefined);
  assert.equal(matchingActionRule(byAction, "v1111111111111111111111"), undefined);
});

after(async () => {
  await Promise.all(temporaryRoots.map((root) => rm(root, { recursive: true, force: true })));
});

async function repositoryWithWorkflow(contents: string): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "offing-actions-"));
  temporaryRoots.push(root);
  const workflows = join(root, ".github", "workflows");
  await mkdir(workflows, { recursive: true });
  await writeFile(join(workflows, "ci.yml"), contents);
  return root;
}

test("finds unsupported action majors with exact line locations", async () => {
  const root = await repositoryWithWorkflow(`name: CI
jobs:
  test:
    steps:
      - uses: actions/checkout@v4
      - uses: "actions/setup-node@v4" # old runtime
      - uses: actions/cache@v4.2.0
      - uses: actions/upload-artifact@v5
      - uses: actions/download-artifact@v3
`);

  const findings = await new GitHubActionsDetector().scan({ root });

  assert.equal(findings.length, 5);
  assert.deepEqual(
    findings.map((finding) => finding.location.line),
    [5, 6, 7, 8, 9],
  );
  assert.equal(findings[0]?.location.path, ".github/workflows/ci.yml");
  assert.equal(findings[4]?.severity, "critical");
});

test("ignores supported, local, Docker, dynamic, and unknown SHA-pinned actions", async () => {
  const root = await repositoryWithWorkflow(`jobs:
  test:
    steps:
      - uses: actions/checkout@v5
      - uses: actions/cache@v6
      - uses: actions/checkout
      - uses: actions/checkout@
      - uses: ./local-action
      - uses: docker://ghcr.io/owner/tool:1
      - uses: owner/action@\${{ inputs.ref }}
      - uses: actions/checkout@aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
`);

  const findings = await new GitHubActionsDetector().scan({ root });

  assert.deepEqual(findings, []);
});

test("returns no findings when the workflows directory is absent", async () => {
  const root = await mkdtemp(join(tmpdir(), "offing-actions-empty-"));
  temporaryRoots.push(root);

  const findings = await new GitHubActionsDetector().scan({ root });

  assert.deepEqual(findings, []);
});

// Issue #113: a SHA-pinned action with a trailing version comment is classified from the comment.
test("classifies a SHA-pinned checkout from its trailing version comment", async () => {
  const root = await repositoryWithWorkflow(`jobs:
  test:
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v3.6.0
`);

  const findings = await new GitHubActionsDetector().scan({ root });

  assert.equal(findings.length, 1);
  assert.equal(findings[0]?.ruleId, "github-actions.checkout.node20");
  assert.equal(findings[0]?.location.line, 4);
  assert.equal(findings[0]?.location.path, ".github/workflows/ci.yml");
  assert.match(
    findings[0]?.summary ?? "",
    /^actions\/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 \(v3.6.0 from the trailing comment\): /,
  );
});

test("accepts every supported comment form", async () => {
  // Deprecated majors (v4) must produce a finding; supported majors (v5) must not.
  const deprecated = [
    "# v4",
    "# v4.1",
    "# v4.1.1",
    "#v4.1.1",
    "# 4.1.1",
    "# v4.1.1 (pinned for security)",
    "# tag=v4.1.1",
    "# version: v4.1.1",
  ];
  const supported = [
    "# v5",
    "# v5.1",
    "# v5.1.1",
    "#v5.1.1",
    "# 5.1.1",
    "# v5.1.1 (pinned for security)",
    "# tag=v5.1.1",
    "# version: v5.1.1",
  ];

  for (const [, comment] of deprecated.entries()) {
    const root = await repositoryWithWorkflow(`jobs:
  test:
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 ${comment}
`);
    const findings = await new GitHubActionsDetector().scan({ root });
    assert.equal(findings.length, 1, `comment "${comment}" must be parsed as a deprecated version`);
    assert.equal(findings[0]?.location.line, 4, `comment "${comment}" must land on line 4`);
  }

  for (const [, comment] of supported.entries()) {
    const root = await repositoryWithWorkflow(`jobs:
  test:
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 ${comment}
`);
    const findings = await new GitHubActionsDetector().scan({ root });
    assert.deepEqual(findings, [], `comment "${comment}" must classify as a supported version`);
  }
});

test("a supported SHA pin with a version comment produces no finding", async () => {
  const root = await repositoryWithWorkflow(`jobs:
  test:
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v5
`);

  const findings = await new GitHubActionsDetector().scan({ root });

  assert.deepEqual(findings, []);
});

test("a known SHA pin without a comment is classified from the bundled map", async () => {
  const root = await repositoryWithWorkflow(`jobs:
  test:
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # latest
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # main
`);

  const findings = await new GitHubActionsDetector().scan({ root });

  assert.equal(findings.length, 1);
  assert.deepEqual(
    findings.map((finding) => finding.location.line),
    [4],
  );
  assert.ok(findings.every((finding) => finding.ruleId === "github-actions.checkout.node20"));
  assert.ok(findings.every((finding) => finding.summary.includes("v4.2.2 from the bundled SHA map")));
});

test("an unknown SHA pin with no usable comment is left unclassified", async () => {
  const root = await repositoryWithWorkflow(`jobs:
  test:
    steps:
      - uses: actions/checkout@aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
`);

  const analysis = await new GitHubActionsDetector().analyze({ root });

  assert.deepEqual(analysis.findings, []);
  assert.deepEqual(analysis.unclassified, [
    {
      component: "actions/checkout",
      reference: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
      reason: "unknown-sha",
      location: { path: ".github/workflows/ci.yml", line: 4 },
    },
  ]);
});

test("rejects malformed and conflicting comment versions", async () => {
  const cases = ["# v4..1", "# v4.1.1.1", "# v3 -> v4", "# v3.6.0 # v4"];

  for (const comment of cases) {
    const root = await repositoryWithWorkflow(`jobs:
  test:
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 ${comment}
`);
    const findings = await new GitHubActionsDetector().scan({ root });
    assert.deepEqual(findings, [], `comment "${comment}" must not be classified`);
  }
});

test("a comment on a tag ref is ignored; the ref decides", async () => {
  const root = await repositoryWithWorkflow(`jobs:
  test:
    steps:
      - uses: actions/checkout@v3 # v5
`);

  const findings = await new GitHubActionsDetector().scan({ root });

  assert.equal(findings.length, 1);
  assert.equal(findings[0]?.ruleId, "github-actions.checkout.node20");
  assert.equal(findings[0]?.location.line, 4);
  assert.match(findings[0]?.summary ?? "", /^actions\/checkout@v3: /);
});

test("CRLF line endings are handled", async () => {
  const root = await repositoryWithWorkflow(
    `jobs:\r\n  test:\r\n    steps:\r\n      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v3.6.0\r\n`,
  );

  const findings = await new GitHubActionsDetector().scan({ root });

  assert.equal(findings.length, 1);
  assert.equal(findings[0]?.location.line, 4);
});

test("quoted uses entries are parsed", async () => {
  const root = await repositoryWithWorkflow(`jobs:
  test:
    steps:
      - uses: "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683" # v3.6.0
`);

  const findings = await new GitHubActionsDetector().scan({ root });

  assert.equal(findings.length, 1);
  assert.equal(findings[0]?.location.line, 4);
});

test("list-item uses entries are parsed", async () => {
  const root = await repositoryWithWorkflow(`jobs:
  test:
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v3.6.0
`);

  const findings = await new GitHubActionsDetector().scan({ root });

  assert.equal(findings.length, 1);
  assert.equal(findings[0]?.location.line, 4);
});

test("two pinned refs in one file get their own lines", async () => {
  const root = await repositoryWithWorkflow(`jobs:
  test:
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v3.6.0
      - uses: actions/setup-node@11bd71901bbe5b1630ceea73d27597364c9af683 # v3
`);

  const findings = await new GitHubActionsDetector().scan({ root });

  assert.deepEqual(
    findings.map((finding) => [finding.ruleId, finding.location.line]),
    [
      ["github-actions.checkout.node20", 4],
      ["github-actions.setup-node.node20", 5],
    ],
  );
});

test("bundled action rules use the registry range around each supported-major hint", async () => {
  const { readFile } = await import("node:fs/promises");
  const { resolve } = await import("node:path");
  const registry = parseRegistry(
    await readFile(resolve("node_modules/@velella/ebb/registry/github-actions.json"), "utf8"),
  ) as {
    rules: Array<{ id: string; purl: string; vers: string; "x-github-actions"?: { supportedFromMajor: number } }>;
  };
  assert.ok(registry.rules.length >= 15);
  for (const rule of registry.rules) {
    const hint = rule["x-github-actions"];
    if (typeof hint?.supportedFromMajor !== "number") continue;
    const { supportedFromMajor } = hint;
    const action = rule.purl.slice("pkg:github/".length);
    const versions = [`${supportedFromMajor - 1}.0.0`, `${supportedFromMajor}.0.0`, `${supportedFromMajor}.1.0`];
    const steps = versions.map((version) => `      - uses: ${action}@v${version}`).join("\n");
    const root = await repositoryWithWorkflow(`jobs:\n  test:\n    steps:\n${steps}\n`);
    const findings = await new GitHubActionsDetector().scan({ root });
    assert.deepEqual(
      findings.filter((finding) => finding.ruleId === rule.id).map((finding) => finding.location.line),
      versions.flatMap((version, index) => (versContains(rule.vers, version) ? [index + 4] : [])),
      `${action} around v${supportedFromMajor}`,
    );
  }
});

const setupDotnetWorkflow = (versions: string): string => `name: CI
jobs:
  build:
    steps:
      - uses: actions/checkout@v7
      - name: Setup .NET
        uses: actions/setup-dotnet@v5
        with:
${versions}
`;

test("a literal dotnet-version for actions/setup-dotnet is judged with the dotnet runtime rules", async () => {
  const root = await repositoryWithWorkflow(setupDotnetWorkflow("          dotnet-version: '6.0.x'"));
  const analysis = await new GitHubActionsDetector().analyze({ root });
  const found = analysis.findings.filter((finding) => finding.ruleId.startsWith("dotnet.runtime."));
  assert.deepEqual(
    found.map((finding) => [finding.ruleId, finding.location.line]),
    [["dotnet.runtime.end-of-support-6.0", 9]],
  );
  assert.match(found[0]!.summary, /installs \.NET 6\.0\.x/);
  assert.ok(found[0]!.sources.some((source) => new URL(source.url).hostname === "dotnet.microsoft.com"));
  assert.deepEqual(analysis.unclassified, []);
});

test("a multi-line dotnet-version is judged per entry at the entry's own line", async () => {
  const root = await repositoryWithWorkflow(
    setupDotnetWorkflow("          dotnet-version: |\n            5.0.x\n            6.0.100\n            10.0.x"),
  );
  const analysis = await new GitHubActionsDetector().analyze({ root });
  assert.deepEqual(
    analysis.findings
      .filter((finding) => finding.ruleId.startsWith("dotnet.runtime."))
      .map((finding) => [finding.ruleId, finding.location.line]),
    [
      ["dotnet.runtime.end-of-support-5.0", 10],
      ["dotnet.runtime.end-of-support-6.0", 11],
      ["dotnet.runtime.end-of-support-10.0", 12],
    ],
  );
});

test("an expression, a floating major, or a pre-release dotnet-version is unclassified, never guessed", async () => {
  const root = await repositoryWithWorkflow(
    setupDotnetWorkflow(
      "          dotnet-version: |\n            ${{ matrix.dotnet }}\n            6.x\n            7.0.100-preview.1",
    ),
  );
  const analysis = await new GitHubActionsDetector().analyze({ root });
  assert.deepEqual(
    analysis.findings.filter((finding) => finding.ruleId.startsWith("dotnet.runtime.")),
    [],
  );
  assert.deepEqual(
    analysis.unclassified.map((item) => [item.location.line, item.reference]),
    [
      [10, "dotnet-version: ${{ matrix.dotnet }}"],
      [11, "dotnet-version: 6.x"],
      [12, "dotnet-version: 7.0.100-preview.1"],
    ],
  );
});

test("dotnet-version is read only for actions/setup-dotnet, and malformed workflows are skipped", async () => {
  const other = await repositoryWithWorkflow(`jobs:
  build:
    steps:
      - uses: example/setup-dotnet-clone@v1
        with:
          dotnet-version: 5.0.x
      - run: echo
        with:
          dotnet-version: 5.0.x
`);
  assert.deepEqual((await new GitHubActionsDetector().analyze({ root: other })).findings, []);
  const malformed = await repositoryWithWorkflow(
    "jobs: [\n  - uses: actions/setup-dotnet@v5\n    with: {dotnet-version: 5.0.x\n",
  );
  assert.deepEqual(await new GitHubActionsDetector().scan({ root: malformed }), []);
  const supported = await repositoryWithWorkflow(setupDotnetWorkflow("          dotnet-version: 10.0.x"));
  const analysis = await new GitHubActionsDetector().analyze({ root: supported });
  assert.deepEqual(
    analysis.findings.map(({ ruleId, severity }) => [ruleId, severity]),
    [["dotnet.runtime.end-of-support-10.0", "low"]],
  );
});

const setupNodeWorkflow = (matrix: string, version: string): string => `name: CI
on: push
jobs:
  test:
    runs-on: ubuntu-latest
${matrix}    steps:
      - uses: actions/checkout@v6
      - uses: actions/setup-node@v6
        with:
${version}
`;

test("a literal node-version for actions/setup-node is judged with the nodejs runtime rules", async () => {
  for (const [written, rule] of [
    ["16", "nodejs.runtime.legacy"],
    ["'18.x'", "nodejs.runtime.eol-18"],
    ["20.11.1", "nodejs.runtime.eol-20"],
  ] as const) {
    const root = await repositoryWithWorkflow(setupNodeWorkflow("", `          node-version: ${written}`));
    const analysis = await new GitHubActionsDetector().analyze({ root });
    assert.deepEqual(
      analysis.findings
        .filter((finding) => finding.ruleId.startsWith("nodejs.runtime."))
        .map((finding) => [finding.ruleId, finding.location.line]),
      [[rule, 10]],
      written,
    );
  }
  const supported = await new GitHubActionsDetector().analyze({
    root: await repositoryWithWorkflow(setupNodeWorkflow("", "          node-version: 24")),
  });
  assert.deepEqual(
    supported.findings
      .filter((finding) => finding.ruleId.startsWith("nodejs."))
      .map(({ ruleId, severity }) => [ruleId, severity]),
    [["nodejs.runtime.eol-24", "low"]],
  );
});

test("a node-version that names a matrix key is judged per entry at the entry's own line", async () => {
  const matrix = "    strategy:\n      matrix:\n        node:\n          - 14\n          - 24\n          - 20\n";
  const root = await repositoryWithWorkflow(setupNodeWorkflow(matrix, "          node-version: ${{ matrix.node }}"));
  const analysis = await new GitHubActionsDetector().analyze({ root });
  assert.deepEqual(
    analysis.findings
      .filter((finding) => finding.ruleId.startsWith("nodejs.runtime."))
      .map((finding) => [finding.ruleId, finding.location.line]),
    [
      ["nodejs.runtime.legacy", 9],
      ["nodejs.runtime.eol-24", 10],
      ["nodejs.runtime.eol-20", 11],
    ],
  );
});

// Issue #1689: the committed fixture locks the held-out `strategy.matrix` shape for newcomers.
const matrixNodeFixtures = resolve("tests/fixtures/github-actions/matrix-node");

test("the matrix-node fixture reports each end-of-life matrix entry at its own line", async () => {
  const analysis = await new GitHubActionsDetector().analyze({ root: resolve(matrixNodeFixtures, "positive") });
  assert.deepEqual(
    analysis.findings
      .filter((finding) => finding.ruleId.startsWith("nodejs.runtime."))
      .map((finding) => [finding.ruleId, finding.location.path, finding.location.line]),
    [
      ["nodejs.runtime.legacy", ".github/workflows/matrix-node.yml", 9],
      ["nodejs.runtime.eol-24", ".github/workflows/matrix-node.yml", 10],
      ["nodejs.runtime.eol-20", ".github/workflows/matrix-node.yml", 11],
      ["nodejs.runtime.legacy", ".github/workflows/matrix-node.yml", 20],
      ["nodejs.runtime.eol-24", ".github/workflows/matrix-node.yml", 20],
    ],
  );
  assert.deepEqual(
    analysis.findings.filter((finding) => finding.ruleId.startsWith("github-actions.")),
    [],
  );
});

test("the matrix-node negative fixture reports only the literal pin among its lookalikes", async () => {
  const analysis = await new GitHubActionsDetector().analyze({ root: resolve(matrixNodeFixtures, "negative") });
  assert.deepEqual(
    analysis.findings.map(({ ruleId, severity, location }) => [ruleId, severity, location.line]),
    [["nodejs.runtime.eol-24", "low", 10]],
  );
  assert.ok(analysis.unclassified.some((item) => item.reference === "node-version: latest"));
  assert.ok(analysis.unclassified.some((item) => item.reference === "node-version: ${{ matrix.node }}"));
});

test("a scheduled Node.js line is a low-severity note on a pinned node-version, and not a range", async () => {
  const pinned = await new GitHubActionsDetector().analyze({
    root: await repositoryWithWorkflow(setupNodeWorkflow("", "          node-version: '22.x'")),
  });
  const found = pinned.findings.filter((finding) => finding.ruleId.startsWith("nodejs.runtime."));
  assert.deepEqual(
    found.map((finding) => [finding.ruleId, finding.severity, finding.deadline]),
    [["nodejs.runtime.eol-22", "low", "2027-04-30"]],
  );

  const range = await new GitHubActionsDetector().analyze({
    root: await repositoryWithWorkflow(setupNodeWorkflow("", "          node-version: '>=22'")),
  });
  assert.deepEqual(
    range.findings.filter((finding) => finding.ruleId.startsWith("nodejs.runtime.")),
    [],
  );
});

test("an expression, a range, or an alias node-version is unclassified, never guessed", async () => {
  for (const written of ["${{ inputs.node }}", "lts/*", ">=18", "latest"]) {
    const root = await repositoryWithWorkflow(setupNodeWorkflow("", `          node-version: '${written}'`));
    const analysis = await new GitHubActionsDetector().analyze({ root });
    assert.deepEqual(
      analysis.findings.filter((finding) => finding.ruleId.startsWith("nodejs.")),
      [],
      written,
    );
    assert.ok(
      analysis.unclassified.some((item) => item.component === "actions/setup-node"),
      written,
    );
  }
});

test("finds an action reference that has trailing whitespace after the ref", async () => {
  const root = await repositoryWithWorkflow(
    "jobs:\n  test:\n    steps:\n      - uses: actions/checkout@v3 \n      - uses: actions/setup-python@v3\n",
  );

  const findings = await new GitHubActionsDetector().scan({ root });

  assert.deepEqual(
    findings.map((finding) => finding.location.line),
    [4, 5],
  );
});

test("rejects malformed Ebb action SHA data before scanning workflow refs", async (context) => {
  const root = await repositoryWithWorkflow("jobs: {}\n");
  const data = getActiveDataSync();
  const read = data.readSync.bind(data);
  const registry = { schemaVersion: "ebb.github-actions-shas.v1" };
  const sha = "a".repeat(40);
  const detector = new GitHubActionsDetector();
  for (const [value, message] of [
    [{ ...registry, actions: [] }, /^Invalid GitHub Actions SHA registry$/],
    [{ ...registry, actions: { checkout: {} } }, /^Invalid GitHub Actions SHA registry entry for checkout$/],
    [
      { ...registry, actions: { "actions/checkout": { [sha]: "main" } } },
      /^Invalid GitHub Actions SHA registry reference for actions\/checkout$/,
    ],
  ] as const) {
    const stub = context.mock.method(data, "readSync", (path: string) =>
      path === "registry/github-actions-shas.json" ? value : read(path),
    );
    try {
      await assert.rejects(detector.analyze({ root }), { message });
    } finally {
      stub.mock.restore();
    }
  }
});

test("a floating Node.js release line is unclassified when it straddles an Ebb rule", async (context) => {
  const data = getActiveDataSync();
  const read = data.readSync.bind(data);
  const path = "registry/nodejs.json";
  const registry = validateRegistryV2(read(path));
  const rule = registry.rules.find(({ id }) => id === "nodejs.runtime.eol-22");
  assert.ok(rule);
  context.mock.method(data, "readSync", (file: string) =>
    file === path ? { ...registry, rules: [{ ...rule, vers: "vers:semver/>=22.0.0|<22.1.0" }] } : read(file),
  );
  const root = await repositoryWithWorkflow(setupNodeWorkflow("", "          node-version: 22"));
  const { findings, unclassified } = await new GitHubActionsDetector().analyze({ root });
  assert.deepEqual(findings, []);
  assert.deepEqual(unclassified, [
    {
      component: "actions/setup-node",
      reference: "node-version: 22",
      reason: '"22" is a floating release line that spans supported and unsupported versions',
      location: { path: ".github/workflows/ci.yml", line: 10 },
    },
  ]);
});

const runnerFixtures = resolve("tests/fixtures/github-actions/runner-labels");

test("runner labels are judged in string, list, and group form with the rule's severity, date, and source", async () => {
  const { findings } = await new GitHubActionsDetector().analyze({ root: resolve(runnerFixtures, "positive") });
  assert.deepEqual(
    findings.map((finding) => [finding.ruleId, finding.location.line, finding.severity, finding.deadline]),
    [
      ["github-actions.runner.ubuntu-20-04", 5, "high", "2025-04-15"],
      ["github-actions.runner.macos-12", 9, "high", "2024-12-03"],
      ["github-actions.runner.windows-2019", 14, "high", "2025-06-30"],
      ["github-actions.runner.ubuntu-22-04", 20, "low", "2027-04-17"],
      ["github-actions.runner.macos-13", 24, "high", "2025-12-08"],
    ],
  );
  assert.ok(findings.every((finding) => finding.sources.length > 0));
});

test("self-hosted and dynamic runner labels are unclassified and produce no runner finding", async () => {
  const analysis = await new GitHubActionsDetector().analyze({ root: resolve(runnerFixtures, "negative") });
  assert.deepEqual(analysis.findings, []);
  assert.deepEqual(
    analysis.unclassified.map(({ reference, location }) => [reference, location.line]),
    [
      ["ubuntu-20.04", 10],
      ["${{ matrix.os }}", 14],
    ],
  );
});

test("every label with an Ebb runner rule is recognized", async () => {
  const registry = JSON.parse(
    await readFile(resolve("node_modules/@velella/ebb/registry/github-actions.json"), "utf8"),
  ) as { rules: Array<{ id: string }> };
  const count = registry.rules.filter(({ id }) => id.startsWith("github-actions.runner.")).length;
  const rules = runnerRuleIndex(validateRegistryV2(await loadDataFile("registry/github-actions.json")).rules);
  assert.equal(rules.size, count);
  const jobs = [...rules.keys()].map((label, index) => `  job${index}:\n    runs-on: ${label}\n`).join("");
  const root = await repositoryWithWorkflow(`jobs:\n${jobs}`);
  const findings = await new GitHubActionsDetector().scan({ root });
  assert.equal(findings.length, count);
});
