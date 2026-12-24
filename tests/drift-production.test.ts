import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import { Ajv2020 } from "ajv/dist/2020.js";
import { parse } from "yaml";

import { productionDrift, type ProductionDriftReport } from "../src/drift/production.js";

const sample = (name: string) => join("tests/fixtures/prod-drift", name);

async function run(name: string) {
  return productionDrift(join(sample(name), "repo"), [join(sample(name), "inventory.json")]);
}

function rows(report: ProductionDriftReport) {
  return report.services.map(({ service, status, code, running, gap }) => ({ service, status, code, running, gap }));
}

const cli = fileURLToPath(new URL("../src/cli.js", import.meta.url));

function capture(args: string[]) {
  const result = spawnSync(process.execPath, [cli, "drift", ...args], { encoding: "utf8" });
  return { code: result.status, text: result.stdout };
}

test("the Lambda sample pairs by declared name, then by directory, and leaves the rest unknown", async () => {
  assert.deepEqual(rows(await run("lambda")), [
    { service: "billing", status: "behind", code: "22", running: "16", gap: { unit: "major", distance: 6 } },
    { service: "mystery", status: "unknown", code: null, running: "18", gap: null },
    { service: "orders", status: "match", code: "22", running: "22", gap: null },
    { service: "reports", status: "behind", code: "3.12", running: "3.9", gap: { unit: "minor", distance: 3 } },
  ]);
});

test("the EKS sample compares the declared cluster version", async () => {
  assert.deepEqual(rows(await run("eks")), [
    { service: "other", status: "unknown", code: null, running: "1.31", gap: null },
    { service: "shop", status: "behind", code: "1.31", running: "1.29", gap: { unit: "minor", distance: 2 } },
  ]);
});

test("the Kubernetes sample compares a workload image and never guesses a private one", async () => {
  assert.deepEqual(rows(await run("k8s")), [
    { service: "shop/Deployment/private", status: "unknown", code: null, running: null, gap: null },
    {
      service: "shop/Deployment/web",
      status: "behind",
      code: "22",
      running: "16.20.2",
      gap: { unit: "major", distance: 6 },
    },
  ]);
});

test("every sample report conforms to its published schema", async () => {
  const schema = JSON.parse(await readFile("schemas/production-drift.v1.schema.json", "utf8")) as object;
  const validate = new Ajv2020().compile(schema);
  for (const name of ["lambda", "eks", "k8s"]) {
    assert.ok(validate(await run(name)), JSON.stringify(validate.errors));
  }
});

test("conflicting sources, a kustomized image and hostile names are not trusted", async (context) => {
  const root = await mkdtemp(join(tmpdir(), "offing-prod-drift-"));
  context.after(() => rm(root, { recursive: true, force: true }));
  for (const directory of ["a/api", "b/api", "k8s"]) await mkdir(join(root, directory), { recursive: true });
  await writeFile(join(root, "a/api/.nvmrc"), "22\n");
  await writeFile(join(root, "b/api/.nvmrc"), "22\n");
  await writeFile(join(root, "k8s/deploy.yaml"), await readFile(join(sample("k8s"), "repo/deploy.yaml")));
  await writeFile(join(root, "k8s/kustomization.yaml"), "images:\n  - name: node\n    newTag: '18'\n");
  await writeFile(
    join(root, "template.yaml"),
    "Resources:\n  F:\n    Type: AWS::Lambda::Function\n    Properties:\n      FunctionName: worker\n      Runtime: !Ref R\n",
  );
  const lambda = join(root, "lambda.json");
  const names = ["api", "worker", "evil\u001b[2J\n# @team"];
  await writeFile(
    lambda,
    JSON.stringify({ Functions: names.map((FunctionName) => ({ FunctionName, Runtime: "nodejs16.x" })) }),
  );
  const report = await productionDrift(root, [lambda, join(sample("k8s"), "inventory.json")]);
  assert.deepEqual(
    report.services.map(({ status }) => status),
    report.services.map(() => "unknown"),
  );
  assert.ok(report.services.every(({ service }) => !/\p{C}/u.test(service)));
  assert.match(report.services.find(({ service }) => service === "api")?.reason ?? "", /More than one directory/);
});

test("the CLI gates on a gap, redacts names and rejects unreadable input", () => {
  const args = [join(sample("lambda"), "repo"), "--inventory", join(sample("lambda"), "inventory.json")];
  const gated = capture([...args, "--check", "--redact"]);
  assert.equal(gated.code, 1);
  assert.match(gated.text, /code 22 {2}running 16 {2}behind by 6 major/);
  assert.doesNotMatch(gated.text, /^billing /m);
  assert.equal(capture(args).code, 0);
  assert.equal(capture(["--inventory", "missing.json"]).code, 2);
  assert.equal(capture(["--inventory", "package.json"]).code, 2);
  assert.equal(capture([...args, "--runtime", "nodejs"]).code, 2);
  assert.equal(capture(["--redact"]).code, 2);
});

test("the sample workflow keeps least-privilege permissions", async () => {
  const workflow = parse(await readFile("templates/workflows/offing-prod-drift.yml", "utf8")) as {
    permissions: object;
    jobs: { report: { permissions: object } };
  };
  assert.deepEqual(workflow.permissions, {});
  assert.deepEqual(workflow.jobs.report.permissions, { contents: "read", issues: "write", "id-token": "write" });
});
