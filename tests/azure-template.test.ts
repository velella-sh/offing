import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { test } from "node:test";

import { parse } from "yaml";

import { COMMANDS } from "../src/completions.js";

interface Parameter {
  name: string;
  type: string;
  default?: unknown;
  values?: string[];
}

interface Step {
  bash?: string;
  task?: string;
  condition?: string;
  env?: Record<string, string>;
  inputs?: Record<string, unknown>;
}

const TEMPLATE = "integrations/azure-pipelines/offing.yml";
const SEVERITIES = ["none", "info", "low", "medium", "high", "critical"];

async function load() {
  const text = await readFile(resolve(TEMPLATE), "utf8");
  const template = parse(text) as { parameters: Parameter[]; steps: Array<Step & Record<string, unknown>> };
  const pkg = JSON.parse(await readFile(resolve("package.json"), "utf8")) as { version: string };
  return { text, template, pkg };
}

test("the Azure template is a step template with typed parameters", async () => {
  const { template } = await load();
  assert.deepEqual(Object.keys(template).sort(), ["parameters", "steps"]);
  assert.ok(template.parameters.length >= 2, "the template declares its parameters");
  for (const parameter of template.parameters) {
    assert.match(parameter.name, /^\w+$/, `parameter "${parameter.name}" is not camelCase`);
    assert.equal(typeof parameter.type, "string", `parameter "${parameter.name}" has no type`);
    assert.ok("default" in parameter, `parameter "${parameter.name}" has no default`);
  }
});

test("the Azure template explicitly gates at high, includes lifecycle flags, and pins data it scans with", async () => {
  const { template } = await load();
  const byName = new Map(template.parameters.map((parameter) => [parameter.name, parameter]));
  const failOn = byName.get("failOn");
  const dataVersion = byName.get("dataVersion");
  assert.ok(failOn, "failOn parameter is missing");
  assert.ok(dataVersion, "dataVersion parameter is missing");
  assert.equal(failOn.default, "high");
  assert.deepEqual(failOn.values, SEVERITIES);
  assert.equal(dataVersion.default, "bundled");
  assert.equal(byName.get("failOnEol")?.type, "boolean");
  assert.equal(byName.get("failOnEol")?.default, false);
  assert.equal(byName.get("failWithin")?.default, "");
  assert.equal(byName.get("scanImage")?.default, "");
});

test("the Azure template pins the Docker image version it is released with", async () => {
  const { template, pkg } = await load();
  const version = template.parameters.find((parameter) => parameter.name === "version");
  assert.ok(version, "version parameter is missing");
  assert.equal(version.default, pkg.version);
});

test("the Azure template uses only declared parameters and documented Offing flags", async () => {
  const { text, template } = await load();
  const declared = new Set(template.parameters.map((parameter) => parameter.name));
  for (const [, name] of text.matchAll(/\$\{\{\s*parameters\.(\w+)\s*\}\}/g)) {
    assert.ok(declared.has(name!), `parameter "${name}" is used but not declared`);
  }

  const scanFlags = new Set(COMMANDS.find((command) => command.name === "scan")!.flags);
  const dockerFlags = new Set(["--rm", "--network"]);
  const bash = template.steps.find((step) => step.bash)!.bash!;
  const used = [...bash.matchAll(/(?<![\w-])(--[\w-]+)/g)]
    .map((match) => match[1]!)
    .filter((flag) => !dockerFlags.has(flag));
  for (const flag of new Set(used)) {
    assert.ok(scanFlags.has(flag), `flag ${flag} is not a documented offing scan flag`);
  }
  for (const flag of ["--fail-on", "--fail-on-eol", "--fail-within", "--image", "--data-version", "--format"]) {
    assert.ok(used.includes(flag), `the template does not use ${flag}`);
  }
});

test("the Azure template runs the pinned Offing Docker image and keeps JUnit reports when a gate fails", async () => {
  const { template, pkg } = await load();
  const bash = template.steps.find((step) => step.bash);
  assert.ok(bash, "scan step is missing");
  assert.ok(bash!.bash!.includes('image="ghcr.io/velella-sh/offing:${OFFING_VERSION}"'));
  assert.ok(bash!.bash!.includes('--format junit > "${OFFING_REPORT}" || status=$?'));
  assert.equal(bash!.env!.OFFING_VERSION, "${{ parameters.version }}");
  assert.equal(bash!.env!.OFFING_REPORT, "${{ parameters.reportName }}");
  assert.equal(bash!.env!.OFFING_SCAN_IMAGE, "${{ parameters.scanImage }}");

  const publish = template.steps.find((step) => step.task === "PublishTestResults@2");
  assert.ok(publish, "PublishTestResults@2 step is missing");
  assert.equal(publish!.condition, "succeededOrFailed()");
  assert.equal(publish!.inputs!.testResultsFormat, "JUnit");
  assert.equal(publish!.inputs!.testResultsFiles, "${{ parameters.reportName }}");
  assert.equal(publish!.inputs!.failTaskOnFailedTests, false);
  assert.ok(template.steps.some((step) => JSON.stringify(step).includes('"${{ parameters.scanImage }}"')));
  assert.ok(template.steps.some((step) => JSON.stringify(step).includes("offing-image-junit.xml")));
  assert.equal(pkg.version.length > 0, true);
});
