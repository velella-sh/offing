import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";

import {
  changedFiles,
  inspectChanges,
  inspectFile,
  internalImport,
  LARGE_DATA_BYTES,
} from "../tools/check-ebb-duplication.js";

const generator = resolve("dist/tools/check-ebb-duplication.js");

function git(root: string, ...args: string[]): string {
  return execFileSync("git", ["-C", root, ...args], { encoding: "utf8" });
}

async function fixtureRepository(files: Record<string, string>): Promise<{ root: string; base: string }> {
  const root = await mkdtemp(join(tmpdir(), "offing-ebb-duplication-"));
  git(root, "init", "--quiet");
  git(root, "config", "user.email", "test@example.com");
  git(root, "config", "user.name", "Test");
  await writeFile(join(root, "README.md"), "base\n");
  git(root, "add", ".");
  git(root, "commit", "--quiet", "-m", "base");
  const base = git(root, "rev-parse", "HEAD").trim();
  for (const [path, content] of Object.entries(files)) {
    await mkdir(join(root, path, ".."), { recursive: true });
    await writeFile(join(root, path), content);
  }
  git(root, "add", ".");
  git(root, "commit", "--quiet", "-m", "change");
  return { root, base };
}

test("the check rejects a fixture for each duplicated-data case", async () => {
  const dateTable = 'export const dates = { "18": "2025-04-30", "20": "2026-04-30", "22": "2027-04-30" };\n';
  const internalImport = 'import { hidden } from "@velella/ebb/dist/src/internal.js";\n';
  const largeData = JSON.stringify({ copied: "x".repeat(LARGE_DATA_BYTES + 1) });
  const { root, base } = await fixtureRepository({
    "src/date-table.ts": dateTable,
    "src/internal.ts": internalImport,
    "src/copied.json": largeData,
  });
  try {
    assert.deepEqual(changedFiles(base, root), ["src/copied.json", "src/date-table.ts", "src/internal.ts"]);
    const findings = inspectChanges(base, root);
    assert.deepEqual(
      findings.map((finding) => `${finding.path}:${finding.kind}`),
      ["src/copied.json:large-data", "src/date-table.ts:date-table", "src/internal.ts:ebb-internal"],
    );
    assert.throws(
      () => execFileSync(process.execPath, [generator, "--base", base], { cwd: root, encoding: "utf8", stdio: "pipe" }),
      (error: unknown) => {
        const failed = error as { status?: number; stderr?: string };
        return failed.status === 1 && (failed.stderr ?? "").includes("src/date-table.ts: date-table");
      },
    );
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test("the check allows public Ebb imports, small data and vendored schemas", async () => {
  const { root, base } = await fixtureRepository({
    "src/allowed.ts": 'import { check } from "@velella/ebb";\nexport const value = check;\n',
    "src/small.json": '{"ok":true}\n',
    "schemas/vendor/big.json": "x".repeat(LARGE_DATA_BYTES + 1),
    "tests/big.json": "x".repeat(LARGE_DATA_BYTES + 1),
  });
  try {
    assert.deepEqual(inspectChanges(base, root), []);
    assert.deepEqual(inspectFile("src/allowed.ts", 'import { supportedVersions } from "@velella/ebb";\n'), []);
    assert.deepEqual(inspectFile("src/blocked.ts", 'import { x } from "@velella/ebb/pick-version";\n').length, 1);
    assert.deepEqual(inspectFile("src/copied.json", "x".repeat(LARGE_DATA_BYTES + 1))[0]?.kind, "large-data");
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test("the command exits cleanly when no changes duplicate Ebb", async () => {
  const root = await mkdtemp(join(tmpdir(), "offing-ebb-duplication-clean-"));
  try {
    git(root, "init", "--quiet");
    git(root, "config", "user.email", "test@example.com");
    git(root, "config", "user.name", "Test");
    await writeFile(join(root, "README.md"), "base\n");
    git(root, "add", ".");
    git(root, "commit", "--quiet", "-m", "base");
    const output = execFileSync(process.execPath, [generator, "--base", "HEAD"], { cwd: root, encoding: "utf8" });
    assert.match(output, /No duplicated Ebb lifecycle data or internals/);
    assert.throws(
      () => execFileSync(process.execPath, [generator, "--unknown"], { cwd: root, encoding: "utf8", stdio: "pipe" }),
      (error: unknown) => (error as { status?: number }).status === 2,
    );
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});

test("every Ebb import in the repository uses an official entry point", async () => {
  const files = git(process.cwd(), "ls-files", "*.ts", "*.tsx", "*.js", "*.mjs", "*.cjs")
    .split("\n")
    // This file and the checker quote blocked specifiers; dist/ holds built bundles.
    .filter((file) => file !== "" && !file.includes("check-ebb-duplication") && !file.startsWith("dist/"));
  const found: string[] = [];
  for (const file of files) {
    const specifier = internalImport(file, await readFile(file, "utf8"));
    if (specifier !== undefined) found.push(`${file}: ${specifier}`);
  }
  assert.deepEqual(found, []);
  assert.equal(internalImport("tests/x.ts", 'import "@velella/ebb/vers/index";'), "@velella/ebb/vers/index");
});
