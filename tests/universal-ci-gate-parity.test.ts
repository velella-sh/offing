import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { Ajv2020 } from "ajv/dist/2020.js";
import { parseAllDocuments } from "yaml";
import { test, type TestContext } from "node:test";

const cli = resolve(process.env.OFFING_018_CLI ?? "dist/src/cli.js");
const action = resolve("dist/src/action.js");

async function repository(t: TestContext) {
  const temp = await mkdtemp(join(tmpdir(), "offing-ci-parity-"));
  t.after(() => rm(temp, { recursive: true, force: true }));
  const root = join(temp, "repo");
  execFileSync("git", ["init", "-q", root]);
  await writeFile(join(root, ".gitattributes"), "package.json export-ignore\n");
  const git = (...args: string[]) => execFileSync("git", args, { cwd: root, encoding: "utf8" }).trim();
  async function commit(version: string) {
    await writeFile(join(root, "package.json"), JSON.stringify({ engines: { node: version } }));
    git("add", "package.json", ".gitattributes");
    git("-c", "user.name=Offing", "-c", "user.email=offing@example.invalid", "commit", "-qm", version);
    return git("rev-parse", "HEAD");
  }
  return { temp, root, base: await commit("24"), head: await commit("16") };
}

test("the public CLI, GitHub Action and GitLab route report the same policy failure", async (t) => {
  const { root, temp, base, head } = await repository(t);
  const flags = ["scan", ".", "--ci", "--json", "--ci-mode", "protect", "--fail-on", "low", "--today", "2026-12-29"];
  const run = (entry: string, args: string[], env: NodeJS.ProcessEnv = {}) =>
    spawnSync(process.execPath, [entry, ...args], { cwd: root, env: { ...process.env, ...env }, encoding: "utf8" });

  const generic = run(cli, [...flags, "--base", base, "--head", head]);
  assert.equal(generic.status, 1, generic.stdout + generic.stderr);
  const codeQuality = join(temp, "quality.json");
  const gitlab = run(cli, [...flags, "--ci-provider", "gitlab", "--code-quality-report", codeQuality], {
    CI_PIPELINE_SOURCE: "merge_request_event",
    CI_MERGE_REQUEST_EVENT_TYPE: "detached",
    CI_MERGE_REQUEST_DIFF_BASE_SHA: base,
    CI_COMMIT_SHA: head,
  });
  assert.equal(gitlab.status, 1, gitlab.stdout + gitlab.stderr);
  assert.ok(JSON.parse(await readFile(codeQuality, "utf8")).length > 0);

  const event = join(temp, "event.json");
  const summary = join(temp, "summary.md");
  const output = join(temp, "output.txt");
  await writeFile(event, JSON.stringify({ merge_group: { base_sha: base, head_sha: head } }));
  const github = run(action, [], {
    GITHUB_EVENT_NAME: "merge_group",
    GITHUB_EVENT_PATH: event,
    GITHUB_STEP_SUMMARY: summary,
    GITHUB_OUTPUT: output,
    GITHUB_WORKSPACE: root,
    RUNNER_TEMP: temp,
    INPUT_MODE: "ci",
    "INPUT_CI-MODE": "protect",
    "INPUT_FAIL-ON-SEVERITY": "low",
    INPUT_TODAY: "2026-12-29",
  });
  assert.equal(github.status, 1, github.stdout + github.stderr);
  const path = (await readFile(output, "utf8")).match(/^ci-decision-path=(.+)$/m)?.[1];
  assert.ok(path);
  const decisions = [generic.stdout, gitlab.stdout, await readFile(path, "utf8")].map((json) => JSON.parse(json));
  const schema = JSON.parse(await readFile("schemas/ci-decision.v1.schema.json", "utf8"));
  const validate = new Ajv2020().compile(schema);
  for (const decision of decisions) assert.ok(validate(decision), JSON.stringify(validate.errors));
  assert.equal(decisions[2].event.event, "merge-group");
  assert.match(await readFile(summary, "utf8"), /policy-fail/);
  const normalized = decisions.map(({ event: _event, ...decision }) => decision);
  assert.deepEqual(normalized[1], normalized[0]);
  assert.deepEqual(normalized[2], normalized[0]);
  assert.ok(decisions[0].findings.introduced.length > 0);
});

test("Protect records missing history and refuses accidental full scans", async (t) => {
  const { root, head } = await repository(t);
  const run = spawnSync(
    process.execPath,
    [cli, "scan", ".", "--ci", "--json", "--base", "a".repeat(40), "--head", head],
    { cwd: root, encoding: "utf8" },
  );
  assert.equal(run.status, 3, run.stdout + run.stderr);
  const decision = JSON.parse(run.stdout);
  assert.equal(decision.status, "inconclusive");
  assert.equal(decision.reason, "base-unavailable");
});

test("generic providers use the explicit pair independent of provider-only environment fields", async (t) => {
  const { root, base, head } = await repository(t);
  const flags = [
    "scan",
    ".",
    "--ci",
    "--json",
    "--base",
    base,
    "--head",
    head,
    "--ci-mode",
    "observe",
    "--today",
    "2026-12-29",
  ];
  const fixtures = [
    { TF_BUILD: "True", BUILD_SOURCEVERSION: head },
    { JENKINS_URL: "https://jenkins.example.invalid/", GIT_COMMIT: head },
    { CIRCLECI: "true", CIRCLE_SHA1: head },
    { BITBUCKET_BUILD_NUMBER: "10", BITBUCKET_COMMIT: head },
    { BUILDKITE: "true", BUILDKITE_COMMIT: head },
  ];
  const run = (env: NodeJS.ProcessEnv) =>
    spawnSync(process.execPath, [cli, ...flags], { cwd: root, env: { ...process.env, ...env }, encoding: "utf8" });
  const expected = run({});
  assert.equal(expected.status, 0, expected.stderr);
  for (const fixture of fixtures) {
    const actual = run(fixture);
    assert.equal(actual.status, expected.status, actual.stderr);
    assert.equal(actual.stdout, expected.stdout);
  }
});

test("the component script uses one evaluation and retains a policy-fail report", async (t) => {
  const { root, temp, base, head } = await repository(t);
  const [spec, body] = parseAllDocuments(await readFile("templates/offing.yml", "utf8"));
  const inputs = (spec?.toJS() as { spec: { inputs: Record<string, { default: string }> } }).spec.inputs;
  const job = (body?.toJS() as { offing: { variables: Record<string, string>; script: string[] } }).offing;
  const report = join(temp, "decision.json");
  const quality = join(temp, "code-quality.json");
  const count = join(temp, "invocations");
  const bin = join(temp, "bin");
  await mkdir(bin);
  await writeFile(
    join(bin, "npx"),
    '#!/bin/sh\nprintf "run\\n" >> "$INVOCATIONS"\nshift 2\nexec "$NODE_BIN" "$OFFING_CLI" "$@"\n',
    { mode: 0o755 },
  );
  const settings = {
    ci_mode: "protect",
    fail_on_severity: "low",
    report_name: report,
    code_quality_report_name: quality,
  };
  const declared = Object.fromEntries(
    Object.entries(job.variables).map(([name, value]) => {
      const input = /\$\[\[ inputs\.(\w+) \]\]/.exec(value)?.[1];
      return [name, input ? (settings[input as keyof typeof settings] ?? inputs[input]?.default) : value];
    }),
  );
  const run = spawnSync("sh", ["-c", job.script.join("\n")], {
    cwd: root,
    encoding: "utf8",
    env: {
      ...process.env,
      ...declared,
      PATH: bin + ":" + process.env.PATH,
      NODE_BIN: process.execPath,
      OFFING_CLI: cli,
      INVOCATIONS: count,
      CI_PIPELINE_SOURCE: "merge_request_event",
      CI_MERGE_REQUEST_EVENT_TYPE: "detached",
      CI_COMMIT_SHA: head,
      CI_MERGE_REQUEST_DIFF_BASE_SHA: base,
    },
  });
  assert.equal(run.status, 1, run.stdout + run.stderr);
  assert.equal(JSON.parse(await readFile(report, "utf8")).status, "policy-fail");
  assert.ok(JSON.parse(await readFile(quality, "utf8")).length);
  assert.equal(await readFile(count, "utf8"), "run\n");
});
