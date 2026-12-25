import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { cp, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, test } from "node:test";

import { validateRegistryV2, type RegistryV2Rule } from "@velella/ebb/registry";

import { kubernetesDetector } from "../src/detectors/kubernetes/index.js";
import { loadDataFile } from "../src/ebb-data.js";
import { scanRepository } from "../src/engine/index.js";
import { planHelmChartReplacements } from "../src/fix/helm-chart.js";

const SAMPLE = "tests/fixtures/helm-chart-successor";
const RULE = "kubernetes.helm-chart.argo.argocd-applicationset.deprecated";
const roots: string[] = [];
after(async () => {
  await Promise.all(roots.map((root) => rm(root, { recursive: true, force: true })));
});

const bundled = async () => validateRegistryV2(await loadDataFile("registry/helm-charts.json")).rules;

/** The bundled rules, with the successor Ebb records for the sample's dependency. */
async function withSuccessor(): Promise<readonly RegistryV2Rule[]> {
  const successor = {
    purl: "pkg:generic/helm-chart/argo/argo-cd",
    vers: "vers:semver/>=4.0.0",
    kind: "successor" as const,
    name: "argo/argo-cd",
  };
  return (await bundled()).map((rule) => (rule.id === RULE ? { ...rule, replacements: [successor] } : rule));
}

const withoutSuccessor = async () => (await bundled()).map((rule) => ({ ...rule, replacements: [] }));

async function sample(extra: Record<string, string> = {}) {
  const root = await mkdtemp(join(tmpdir(), "offing-helm-fix-"));
  roots.push(root);
  await cp(SAMPLE, root, { recursive: true });
  for (const [path, contents] of Object.entries(extra)) await writeFile(join(root, path), contents);
  const result = await scanRepository(root, [kubernetesDetector], { noCache: true });
  const reasons: string[] = [];
  const plan = (load = withSuccessor) => planHelmChartReplacements(result, (_, reason) => reasons.push(reason), load);
  return { root, reasons, plan };
}

test("the deprecated dependency moves to the successor chart and version Ebb names", async () => {
  const { root, plan } = await sample();
  const [patch, ...others] = await plan();
  assert.equal(others.length, 0);
  assert.match(patch!.warnings![0]!, /helm dependency update/);
  execFileSync("git", ["apply", "-"], { cwd: root, input: `${patch!.diff}\n` });
  assert.equal(
    await readFile(join(root, "Chart.yaml"), "utf8"),
    (await readFile(join(SAMPLE, "Chart.yaml"), "utf8"))
      .replace("name: argocd-applicationset", "name: argo-cd")
      .replace('"1.12.1"', '"4.0.0"'),
  );
  assert.deepEqual((await scanRepository(root, [kubernetesDetector], { noCache: true })).findings, []);
});

test("nothing changes without a successor, with a lockfile, or when values configure the old chart", async () => {
  const cases: [Record<string, string>, RegExp, typeof withSuccessor][] = [
    [{}, /names no successor/, withoutSuccessor],
    [{ "Chart.lock": "dependencies: []\n" }, /Chart\.lock/, withSuccessor],
    [
      { "values.yaml": "argocd-applicationset:\n  replicaCount: 2\n" },
      /values set `argocd-applicationset`/,
      withSuccessor,
    ],
  ];
  for (const [extra, reason, load] of cases) {
    const { reasons, plan } = await sample(extra);
    assert.deepEqual(await plan(load), []);
    assert.match(reasons.join("\n"), reason);
  }
});
