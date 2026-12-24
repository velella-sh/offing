import assert from "node:assert/strict";
import { readFile, readdir } from "node:fs/promises";
import { join, resolve } from "node:path";
import { test } from "node:test";

interface PatternFile {
  schemaVersion: string;
  patterns: Array<{ id: string; description: string; regex: string }>;
}

const patterns = await readFile(resolve("integrations/detection-patterns.json"), "utf8");
const parsed = JSON.parse(patterns) as PatternFile;
const compiled = parsed.patterns.map((pattern) => ({ ...pattern, expression: new RegExp(pattern.regex) }));
const matchesAny = (text: string) => compiled.some((pattern) => pattern.expression.test(text));

test("the published detection patterns cover each Offing token and are shown in the integration page", async () => {
  assert.equal(parsed.schemaVersion, "offing.integration-patterns.v1");
  assert.deepEqual(
    new Map(compiled.map((pattern) => [pattern.id, pattern.expression])),
    new Map([
      ["github-action", /\bvelella-sh\/offing\b/],
      ["npm-package", /@velella\/offing/],
      ["cli-scan", /\boffing\s+scan\b/],
      ["docker-image", /\bghcr\.io\/velella-sh\/offing(?:[:@][^\s'"`]+)?/],
    ]),
  );
  const doc = await readFile(resolve("docs/INTEGRATIONS.md"), "utf8");
  for (const pattern of parsed.patterns) {
    assert.ok(doc.includes(pattern.regex), `docs/INTEGRATIONS.md shows ${pattern.id}`);
  }
  for (const sample of [
    "uses: velella-sh/offing@v1.0.0",
    "npx --yes @velella/offing@1.0.0 scan .",
    "offing scan . --fail-on high",
    "ghcr.io/velella-sh/offing:1.0.0",
  ]) {
    assert.ok(matchesAny(sample), sample);
  }
});

test("every pinned CI template and documented integration example matches a detection pattern", async () => {
  const templates = [
    "templates/workflows/offing.yml",
    "templates/forgejo/offing.yml",
    "templates/offing.yml",
    "integrations/bitbucket/bitbucket-pipelines.yml",
    "integrations/azure-pipelines/offing.yml",
    "integrations/jenkins/Jenkinsfile",
    "integrations/circleci/orb.yml",
  ];
  for (const path of templates) {
    const text = await readFile(resolve(path), "utf8");
    assert.ok(matchesAny(text), path);
  }

  const roots = ["docs"];
  const files: string[] = [];
  for (const root of roots) {
    for (const entry of await readdir(resolve(root), { withFileTypes: true, recursive: true })) {
      if (!entry.isFile() || !entry.name.endsWith(".md")) continue;
      const path = join(entry.parentPath, entry.name);
      if (path.includes("/rules/") || path.includes("/eol/") || path.includes("/api/") || path.includes("/assets/"))
        continue;
      files.push(path);
    }
  }
  files.push(resolve("README.md"));
  let examples = 0;
  for (const path of files) {
    const text = await readFile(path, "utf8");
    for (const match of text.matchAll(/```[\w-]*\n([\s\S]*?)\n```/g)) {
      const block = match[1]!;
      if (!/(?:velella-sh\/offing|@velella\/offing|offing\s+scan|ghcr\.io\/velella-sh\/offing)/.test(block)) continue;
      examples += 1;
      assert.ok(matchesAny(block), `${path} example: ${block.slice(0, 120)}`);
    }
  }
  assert.ok(examples >= 10, `checked ${examples} documentation examples`);
});
