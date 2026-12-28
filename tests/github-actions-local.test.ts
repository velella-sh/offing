import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, symlink, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import test from "node:test";

import { GitHubActionsDetector } from "../src/detectors/github-actions.js";
import { renderFindingText } from "../src/reporters/text.js";
import { scanWithBuiltIns } from "../src/scan-builtins.js";

async function repository(files: Record<string, string>): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "offing-local-"));
  for (const [path, text] of Object.entries(files)) {
    await mkdir(dirname(join(root, path)), { recursive: true });
    await writeFile(join(root, path), text);
  }
  return root;
}

const workflow = (...uses: string[]): string =>
  `on: push\njobs:\n${uses.map((use, index) => `  j${index}:\n    uses: ${use}\n`).join("")}`;
const steps = (...uses: string[]): string =>
  `on: push\njobs:\n  a:\n    runs-on: ubuntu-latest\n    steps:\n${uses.map((use) => `      - uses: ${use}\n`).join("")}`;
const composite = (body: string): string => `runs:\n  using: composite\n  steps:\n${body}`;

test("follows reusable workflows and composite actions and shows the path to each finding", async () => {
  const root = await repository({
    ".github/workflows/ci.yml": workflow("./.github/workflows/build.yml"),
    ".github/workflows/build.yml": steps("$/.github/actions/outer"),
    ".github/actions/outer/action.yml": composite("    - uses: ./tools/inner\n"),
    "tools/inner/action.yaml": composite(
      [
        "    - uses: actions/checkout@v2",
        "    - uses: actions/setup-node@v6",
        "      with:\n        node-version: 16",
        "    - run: echo '::set-output name=a::b'\n      shell: bash\n",
      ].join("\n"),
    ),
  });
  try {
    const { findings, unclassified } = await scanWithBuiltIns(root, {
      noCache: true,
    });
    const inner = findings.filter(({ location }) => location.path === "tools/inner/action.yaml");
    const chain = [
      ".github/workflows/ci.yml",
      "./.github/workflows/build.yml",
      "$/.github/actions/outer",
      "./tools/inner",
    ];
    assert.equal(inner.length, 3, JSON.stringify(findings));
    for (const finding of inner) {
      assert.deepEqual(finding.dependencyPath, chain);
      assert.ok(renderFindingText(finding).includes(`Path: ${chain.join(" > ")}`));
    }
    assert.equal(unclassified?.count ?? 0, 0);
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test("ends cycles and deep chains, and never reads outside the repository", async () => {
  const outside = await repository({
    "action.yml": composite("    - uses: actions/checkout@v2\n"),
  });
  const deep = Object.fromEntries(
    Array.from({ length: 12 }, (_, index) => [`d${index}/action.yml`, composite(`    - uses: ./d${index + 1}\n`)]),
  );
  const root = await repository({
    ".github/workflows/ci.yml": steps("./a", "./d0", "./../escape", "./link", "./missing"),
    "a/action.yml": composite("    - uses: ./b\n"),
    "b/action.yml": composite("    - uses: ./a\n"),
    ...deep,
  });
  try {
    await symlink(outside, join(root, "link"), "junction");
    const { findings, unclassified } = await new GitHubActionsDetector().analyze({ root });
    assert.deepEqual(findings, []);
    assert.deepEqual(unclassified.map(({ reference, reason }) => `${reference}: ${reason.split(" (")[0]}`).sort(), [
      "./../escape: the path leaves the repository",
      "./a: the reference is part of a cycle",
      "./d10: local references are nested more than 10 deep",
      "./link: the path leaves the repository",
      "./missing: no action.yml is at this path in the repository",
    ]);
  } finally {
    await rm(root, { recursive: true, force: true });
    await rm(outside, { recursive: true, force: true });
  }
});
