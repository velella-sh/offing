import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

import { npmDetector } from "../src/detectors/npm/index.js";
import type { Finding, Severity } from "../src/domain.js";
import { exposureFromUsage, selectByExposure } from "../src/exposure.js";
import { scanRepository } from "../src/engine/index.js";
import { renderSummary } from "../src/github-action.js";

interface Vector {
  id?: string;
  usages?: number;
  pulledIn?: boolean;
  severity?: Severity;
  deadline?: string;
}

const vectors = JSON.parse(await readFile("docs/spec/exposure/conformance/fixtures.json", "utf8")) as {
  states: { name: string; finding: Vector; state: string }[];
  order: { findings: Vector[]; expected: string[] };
};

function finding({ id = "f", usages, pulledIn, severity = "low", deadline }: Vector): Finding {
  const location = { path: "package.json", line: 1 };
  return {
    id,
    ruleId: id,
    detector: "npm",
    title: id,
    summary: id,
    severity,
    confidence: "exact",
    location,
    sources: [],
    ...(deadline ? { deadline } : {}),
    ...(pulledIn ? { dependencyPath: ["parent", id] } : {}),
    ...(usages === undefined
      ? {}
      : { usages: [], impact: { usageCount: usages, affectedFiles: usages, level: "low" } }),
  };
}

test("the implementation meets the exposure v1 state and order vectors", () => {
  for (const { name, finding: input, state } of vectors.states)
    assert.equal(exposureFromUsage(finding(input)).state, state, name);
  const findings = vectors.order.findings.map(finding);
  const all = selectByExposure(findings, true);
  assert.deepEqual(
    all.shown.map(({ id }) => id),
    vectors.order.expected,
  );
  assert.equal(all.omitted, 0);
  const selected = selectByExposure(findings);
  assert.equal(selected.omitted, 1);
  assert.ok(selected.shown.every(({ id }) => id !== "unused-critical"));
});

test("the job summary leaves unused findings out unless show-all or diff mode asks for them", () => {
  const findings = [finding({ id: "used", usages: 1 }), finding({ id: "unused", usages: 0 })];
  const summary = (showAll: boolean, diff?: Parameters<typeof renderSummary>[6]) =>
    renderSummary(
      findings,
      false,
      "high",
      undefined,
      false,
      undefined,
      diff,
      undefined,
      undefined,
      undefined,
      undefined,
      0,
      showAll,
    );
  assert.match(summary(false), /1 finding omitted: no source usage found/);
  assert.doesNotMatch(summary(false), /\| unused \|/);
  assert.match(summary(true), /\| unused \|/);
  assert.match(summary(false, { base: "a", head: "b", fixed: [], unchanged: 0 }), /\| unused \|/);
});

test("a package that code or configuration names is never reported as unused", async (t) => {
  const uses: Record<string, [string, string]> = {
    "node-sass": ["package.json", ""],
    "babel-eslint": [".eslintrc", '{ "parser": "babel-eslint" }'],
    vue: ["src/main.js", "import Vue from 'vue/dist/vue.esm';"],
    request: ["src/App.vue", "<script>\nimport request from 'request';\n</script>"],
  };
  for (const [name, [file, contents]] of Object.entries(uses)) {
    const root = await mkdtemp(join(tmpdir(), "offing-exposure-mention-"));
    t.after(() => rm(root, { recursive: true, force: true }));
    await mkdir(join(root, "src"));
    const manifest = { devDependencies: { [name]: name === "vue" ? "^2.6.0" : "*" } };
    const findings = async (): Promise<Finding[]> => (await scanRepository(root, [npmDetector])).findings;
    await writeFile(join(root, "package.json"), JSON.stringify(manifest));
    const unused = await findings();
    assert.ok(selectByExposure(unused).omitted > 0, `${name} alone is unused`);
    if (file === "package.json")
      await writeFile(join(root, file), JSON.stringify({ ...manifest, scripts: { build: `${name} src -o dist` } }));
    else await writeFile(join(root, file), contents);
    assert.equal(selectByExposure(await findings()).omitted, 0, `${name} is named in ${file}`);
  }
});

test("the conformance test passes against the built CLI", () => {
  const out = execFileSync(process.execPath, ["docs/spec/exposure/conformance/check.mjs", "--cli", "dist/src/cli.js"], {
    encoding: "utf8",
  });
  assert.match(out, /vectors passed/);
});
