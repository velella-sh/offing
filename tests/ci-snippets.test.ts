import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { test } from "node:test";

import { parseDocument } from "yaml";

import { runCli } from "./cli-runner.js";

const root = resolve(import.meta.dirname, "../..");
const jenkins = await readFile(resolve(root, "integrations/jenkins/Jenkinsfile"), "utf8");
const bitbucket = await readFile(resolve(root, "integrations/bitbucket/bitbucket-pipelines.yml"), "utf8");

function dockerTemplateScripts(): string[] {
  const document = parseDocument(bitbucket);
  assert.equal(document.errors.length, 0);
  const bitbucketScript = (
    document.toJS() as { pipelines: { default: Array<{ step: { script: string[] } }> } }
  ).pipelines.default[0]!.step.script.join("\n");
  const jenkinsScript = jenkins.match(/sh '''([\s\S]*?)'''/)?.[1];
  assert.ok(jenkinsScript, "the Jenkinsfile has an sh script");
  return [jenkinsScript, bitbucketScript];
}

test("the Jenkinsfile runs the pinned Offing Docker image and reports before the gate can fail the build", () => {
  assert.match(jenkins, /^pipeline \{/m);
  assert.match(jenkins, /agent any/);
  assert.match(jenkins, /stage\('Offing lifecycle scan'\)/);
  assert.match(jenkins, /image="ghcr\.io\/velella-sh\/offing:\d+\.\d+\.\d+"/);
  assert.match(jenkins, /docker run --rm --network none/);
  assert.match(jenkins, /--fail-on \$OFFING_FAIL_ON/);
  assert.match(jenkins, /--fail-on-eol/);
  assert.match(jenkins, /--fail-within/);
  assert.match(jenkins, /scan --image "\$target"/);
  assert.match(jenkins, /offing-report\.xml/);
  assert.match(jenkins, /offing-image-report\.xml/);
  assert.match(jenkins, /post \{\s*always \{\s*junit allowEmptyResults: true, testResults:/);
});

test("the Bitbucket pipeline runs one Docker-based Offing step that reports before it gates", () => {
  const document = parseDocument(bitbucket);
  assert.equal(document.errors.length, 0);
  const config = document.toJS() as {
    pipelines: {
      default: Array<{
        step: { name: string; image: string; services: string[]; script: string[]; artifacts: string[] };
      }>;
    };
  };
  assert.equal(config.pipelines.default.length, 1);
  const { step } = config.pipelines.default[0]!;
  assert.equal(step.name, "Offing lifecycle scan");
  assert.equal(step.image, "docker:27-cli");
  assert.deepEqual(step.services, ["docker"]);
  assert.equal(step.script.length, 1);
  const script = step.script[0]!;
  assert.match(script, /image="ghcr\.io\/velella-sh\/offing:\d+\.\d+\.\d+"/);
  assert.match(script, /docker run --rm --network none/);
  assert.match(script, /scan "\/workspace\/\$\{path#\.\/\}" \$gate_args --json > offing-report\.json/);
  assert.match(script, /--fail-on-eol/);
  assert.match(script, /--fail-within/);
  assert.match(script, /scan --image "\$target"/);
  assert.deepEqual(step.artifacts, ["offing-report.json", "offing-image-report.json"]);
});

test("every Offing flag the CI templates pass appears in offing --help", async () => {
  const dockerOnly = new Set(["--rm", "--network"]);
  const flags = new Set(
    dockerTemplateScripts().flatMap((script) =>
      [...script.matchAll(/--[\w-]+/g)].map(([flag]) => flag).filter((flag) => !dockerOnly.has(flag)),
    ),
  );
  assert.ok(flags.size > 0);
  assert.ok(flags.has("--fail-on"));
  const help = await runCli(["--help", "--all"]);
  assert.equal(help.code, 0, help.stderr);
  for (const flag of flags) assert.ok(help.stdout.includes(flag), `${flag} is missing from --help`);
});
