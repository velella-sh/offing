import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { after, test } from "node:test";

import { kubernetesDetector } from "../src/detectors/kubernetes/index.js";
import { scanRepository } from "../src/engine/index.js";
import { planFixReport } from "../src/fix/index.js";

const roots: string[] = [];
after(async () => {
  await Promise.all(roots.map((root) => rm(root, { recursive: true, force: true })));
});

async function repository(files: Record<string, string>): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "offing-helm-charts-"));
  roots.push(root);
  for (const [path, contents] of Object.entries(files)) {
    await mkdir(dirname(join(root, path)), { recursive: true });
    await writeFile(join(root, path), contents);
  }
  return root;
}

const GRAFANA = "https://grafana.github.io/helm-charts";
const CHART = `apiVersion: v2
name: sample
version: 0.1.0
dependencies:
  - name: loki-stack
    version: "2.10.2"
    repository: ${GRAFANA}
  - name: kubeapps
    version: 1.0.0
    repository: https://charts.bitnami.com/bitnami
  - name: loki
    version: 6.0.0
    repository: ${GRAFANA}
  - name: k8s-monitoring
    version: ^1.0.0
    repository: ${GRAFANA}
`;
const HELMFILE = `repositories:
  - name: grafana
    url: ${GRAFANA}
releases:
  - name: logs
    chart: grafana/promtail
    version: 6.16.0
  - name: local
    chart: ./charts/app
  - name: templated
    chart: grafana/promtail
    version: "{{ .Values.version }}"
`;
const ARGO = `apiVersion: argoproj.io/v1alpha1
kind: Application
spec:
  source:
    repoURL: ${GRAFANA}
    chart: tempo
    targetRevision: 1.0.0
---
apiVersion: argoproj.io/v1alpha1
kind: ApplicationSet
spec:
  template:
    spec:
      sources:
        - repoURL: https://argoproj.github.io/argo-helm
          chart: argo
          targetRevision: 1.0.0
`;

test("deprecated charts are reported in Chart.yaml, helmfile, and Argo CD with their exact line", async () => {
  const root = await repository({ "app/Chart.yaml": CHART, "helmfile.yaml": HELMFILE, "argo/apps.yaml": ARGO });
  const { findings, unclassified } = await kubernetesDetector.analyze({ root });
  assert.deepEqual(findings.map(({ ruleId, location }) => `${location.path}:${location.line} ${ruleId}`).sort(), [
    "app/Chart.yaml:5 kubernetes.helm-chart.grafana.loki-stack.deprecated",
    "app/Chart.yaml:8 kubernetes.helm-chart.bitnami.kubeapps.deprecated",
    "argo/apps.yaml:16 kubernetes.helm-chart.argo.argo.deprecated",
    "argo/apps.yaml:6 kubernetes.helm-chart.grafana.tempo.deprecated",
    "helmfile.yaml:6 kubernetes.helm-chart.grafana.promtail.deprecated",
  ]);
  assert.deepEqual(
    (unclassified ?? []).map(({ location }) => `${location.path}:${location.line}`),
    ["helmfile.yaml:12"],
  );
});

test("an extensionless Kustomization is still read for API versions", async () => {
  const root = await repository({
    Kustomization: "patches:\n  - target:\n      group: batch\n      version: v1beta1\n      kind: CronJob\n",
  });
  const { findings } = await kubernetesDetector.analyze({ root });
  assert.deepEqual(
    findings.map(({ ruleId }) => ruleId),
    ["kubernetes.batch.cronjob.v1beta1.removed"],
  );
});

test("offing fix refuses a deprecated chart and leaves it unchanged", async () => {
  const root = await repository({ "Chart.yaml": CHART });
  const result = await scanRepository(root, [kubernetesDetector], { noCache: true });
  const { patches, refusals } = await planFixReport(result);
  assert.deepEqual(patches, []);
  assert.equal(refusals.length, 2);
  assert.match(refusals[0]!.reason, /does not change Helm chart versions/);
});
