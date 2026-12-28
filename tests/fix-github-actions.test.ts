import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { after, test } from "node:test";

import { loadShaRegistry } from "../src/detectors/github-actions.js";
import { builtInDetectors as detectors } from "../src/detectors/index.js";
import { scanRepository } from "../src/engine/index.js";
import { githubActionsUsesFixer } from "../src/fix/github-actions.js";

const fixtures = resolve("tests/fixtures/fix-github-actions");
const temporaryRoots: string[] = [];

after(async () => {
  await Promise.all(temporaryRoots.map((root) => rm(root, { recursive: true, force: true })));
});

async function repository(workflow: string): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "offing-fix-actions-"));
  temporaryRoots.push(root);
  await mkdir(join(root, ".github", "workflows"), { recursive: true });
  await writeFile(join(root, ".github", "workflows", "ci.yml"), workflow);
  return root;
}

test("the fixer output matches the after fixture and keeps SHA pins, floating refs and comments", async () => {
  const before = await readFile(join(fixtures, "before.yml"), "utf8");
  const after = await readFile(join(fixtures, "after.yml"), "utf8");
  const root = await repository(before);
  const patches = await githubActionsUsesFixer.plan(await scanRepository(root, detectors));

  assert.equal(patches.length, 1);
  assert.equal(patches[0]!.path, ".github/workflows/ci.yml");
  // renderDiff emits one hunk spanning the first to the last change, so rebuild the new side of it and compare with the fixture.
  const hunk = patches[0]!.diff.split("\n").slice(2);
  const start = Number(/^@@ -(\d+)/.exec(hunk[0]!)![1]) - 1;
  const rebuilt = hunk
    .slice(1)
    .filter((line) => !line.startsWith("-"))
    .map((line) => line.slice(1));
  assert.deepEqual(rebuilt, after.split("\n").slice(start, start + rebuilt.length));
  assert.ok(patches[0]!.diff.includes("\n-      - uses: actions/checkout@v4\n"));
  assert.ok(rebuilt.includes("      - uses: actions/checkout@0123456789abcdef0123456789abcdef01234567 # v4.1.1"));
  assert.ok(rebuilt.includes("      - uses: actions/checkout@main"));
  assert.equal(await readFile(join(root, ".github", "workflows", "ci.yml"), "utf8"), before);
});

test("the planned patch is idempotent: scanning the fixed file plans nothing", async () => {
  const root = await repository(await readFile(join(fixtures, "after.yml"), "utf8"));
  assert.deepEqual(await githubActionsUsesFixer.plan(await scanRepository(root, detectors)), []);
});

test("a workflow without a trailing newline is left alone", async () => {
  const root = await repository("jobs:\n  t:\n    steps:\n      - uses: actions/checkout@v4");
  assert.deepEqual(await githubActionsUsesFixer.plan(await scanRepository(root, detectors)), []);
});

const pins = (await loadShaRegistry()).get("actions/checkout")!;
const releases = (major: number) =>
  [...pins]
    .filter(([, tag]) => tag.startsWith(`v${major}.`))
    .sort(([, a], [, b]) => a.localeCompare(b, "en", { numeric: true }));
const [oldSha, oldTag] = releases(4)[0]!;
const [newSha, newTag] = releases(5).at(-1)!;
const unknownSha = "0123456789abcdef0123456789abcdef01234567";

async function planLines(...uses: string[]) {
  const steps = uses.map((line) => `      - uses: ${line}\n`).join("");
  const root = await repository(`jobs:\n  t:\n    steps:\n${steps}`);
  const refusals: string[] = [];
  const patches = await githubActionsUsesFixer.plan(await scanRepository(root, detectors), (_, reason) =>
    refusals.push(reason),
  );
  const added = (patches[0]?.diff ?? "").split("\n").filter((line) => /^\+\s+- uses:/.test(line));
  return { added: added.map((line) => line.split("uses: ")[1]), refusals, warnings: patches[0]?.warnings ?? [] };
}

test("a SHA pin and its version comment move together to the recorded release, with its source", async () => {
  const { added, warnings } = await planLines(
    `actions/checkout@${oldSha} # ${oldTag}`,
    `actions/checkout@${oldSha}`,
    `"actions/checkout@${oldSha}" # tag=${oldTag} (reviewed)`,
  );
  assert.deepEqual(added, [
    `actions/checkout@${newSha} # ${newTag}`,
    `actions/checkout@${newSha} # ${newTag}`,
    `"actions/checkout@${newSha}" # tag=${newTag} (reviewed)`,
  ]);
  assert.deepEqual(warnings, [
    `actions/checkout is pinned to ${newSha} (${newTag}). Check the SHA at https://github.com/actions/checkout/releases/tag/${newTag}`,
  ]);
});

test("a SHA pin whose comment disagrees with the SHA map is refused", async () => {
  const { added, refusals } = await planLines(`actions/checkout@${newSha} # v4`);
  assert.deepEqual(added, []);
  assert.deepEqual(refusals, [`The version comment says v4, but the pinned SHA is recorded as ${newTag}.`]);
});

test("a SHA the map does not record is left alone, whatever its comment says", async () => {
  const { added, refusals } = await planLines(`actions/checkout@${unknownSha} # v4`);
  assert.deepEqual(added, []);
  assert.deepEqual(refusals, ["The pinned SHA is not a recorded release, so its version cannot be checked."]);
});

test("a SHA pin is refused when no SHA is recorded for the target major", async (context) => {
  const root = await repository(`jobs:\n  t:\n    steps:\n      - uses: actions/checkout@${oldSha}\n`);
  const result = await scanRepository(root, detectors);
  const findings = result.findings.map((finding) => ({ ...finding, replacement: "actions/checkout@v999 or later" }));
  const refuse = context.mock.fn();
  assert.deepEqual(await githubActionsUsesFixer.plan({ ...result, findings }, refuse), []);
  assert.equal(refuse.mock.calls[0]?.arguments[1], "No commit SHA is recorded for actions/checkout@v999.");
});
