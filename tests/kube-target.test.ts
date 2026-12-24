import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";

import { validateConfig } from "../src/config.js";
import { kubernetesDetector } from "../src/detectors/kubernetes/index.js";
import { loadDataFile } from "../src/ebb-data.js";
import { scanRepository } from "../src/engine/index.js";
import { newestAllowed } from "../src/kube-target.js";

test("reads the newest release a chart constraint allows, and nothing from an open one", () => {
  const cases: [string, [number, number] | undefined][] = [
    [">=1.19.0-0 <1.22.0-0", [1, 21]],
    [">= 1.19, < 1.22.5", [1, 22]],
    ["<=1.24", [1, 24]],
    ["~1.21.0", [1, 21]],
    ["1.20 - 1.23", [1, 23]],
    ["<1.20 || >=1.22 <1.25", [1, 24]],
    [">=1.19.0-0", undefined],
    ["^1.19", undefined],
    ["<1.20 || >=1.25", undefined],
    ["latest", undefined],
  ];
  for (const [constraint, expected] of cases) assert.deepEqual(newestAllowed(constraint), expected, constraint);
});

const manifest = (apiVersion: string, kind: string): string =>
  `apiVersion: ${apiVersion}\nkind: ${kind}\nmetadata:\n  name: a\n`;

test("judges sample manifests and charts against several target versions", async (t) => {
  const root = await mkdtemp(join(tmpdir(), "offing-kube-"));
  t.after(async () => {
    delete process.env.OFFING_KUBE_VERSION;
    await rm(root, { recursive: true, force: true });
  });
  await mkdir(join(root, "chart", "templates"), { recursive: true });
  await writeFile(join(root, "ingress.yaml"), manifest("networking.k8s.io/v1beta1", "Ingress"));
  await writeFile(join(root, "chart", "Chart.yaml"), 'apiVersion: v2\nname: c\nkubeVersion: "<1.25.0-0"\n');
  await writeFile(join(root, "chart", "templates", "cronjob.yaml"), manifest("batch/v1beta1", "CronJob"));
  await writeFile(join(root, "chart", "templates", "ingress.yaml"), manifest("extensions/v1beta1", "Ingress"));

  const paths = async (): Promise<string[]> =>
    (await scanRepository(root, [kubernetesDetector], { noCache: true })).findings.map(({ location }) => location.path);
  const all = ["chart/templates/cronjob.yaml", "chart/templates/ingress.yaml", "ingress.yaml"];

  // No target: the chart stops before 1.25, the plain manifest has no bound.
  assert.deepEqual(await paths(), ["chart/templates/ingress.yaml", "ingress.yaml"]);

  await writeFile(join(root, ".offing.json"), '{ "kubeVersion": "1.21" }');
  assert.deepEqual(await paths(), []);

  for (const [version, expected] of [
    ["1.21", []],
    ["1.22", ["chart/templates/ingress.yaml", "ingress.yaml"]],
    ["v1.25.3", all],
  ] as const) {
    process.env.OFFING_KUBE_VERSION = version;
    assert.deepEqual(await paths(), expected, version);
  }

  process.env.OFFING_KUBE_VERSION = "newest";
  await assert.rejects(paths(), /must look like 1\.29/);
});

test("every removed-API rule states its removal version", async () => {
  const data = (await loadDataFile("registry/kubernetes.json")) as {
    rules: { id: string; purl: string; event: string; summary: string }[];
  };
  const apis = data.rules.filter(
    ({ purl, event }) => event === "removed" && /^pkg:generic\/kubernetes\/(?!feature-gate\/)[^/]+\/[A-Z]/.test(purl),
  );
  assert.ok(apis.length >= 50);
  for (const { id, summary } of apis) assert.match(summary, / no longer served as of v\d+\.\d+/, id);
});

test("rejects a kubeVersion setting that is not a version", () => {
  assert.equal(validateConfig({ kubeVersion: "1.29" }).kubeVersion, "1.29");
  assert.throws(() => validateConfig({ kubeVersion: ">=1.29" }), /Invalid kubeVersion/);
});
