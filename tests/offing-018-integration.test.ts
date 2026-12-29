import assert from "node:assert/strict";
import { execFile, spawnSync } from "node:child_process";
import { mkdir, mkdtemp, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { test, type TestContext } from "node:test";
import { promisify } from "node:util";
import { Ajv2020 } from "ajv/dist/2020.js";

const exec = promisify(execFile);
const cli = resolve(process.env.OFFING_018_CLI ?? "dist/src/cli.js");
const workflow = ".github/workflows/offing.yml";
const manifest = JSON.stringify({ name: "fixture", dependencies: { request: "2.88.2" } });
const git = (root: string, ...args: string[]) => exec("git", ["-C", root, ...args]);
const offing = (root: string, ...args: string[]) =>
  exec(process.execPath, [cli, ...args], { cwd: root, timeout: 45000 });

async function workspace(t: TestContext): Promise<string> {
  const root = await mkdtemp(join(tmpdir(), "offing-o18-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  return root;
}

async function repository(root: string, name: string, files: Record<string, string>) {
  const dir = join(root, name);
  await mkdir(dir);
  await git(dir, "init", "--quiet");
  for (const [file, contents] of Object.entries(files)) {
    await mkdir(dirname(join(dir, file)), { recursive: true });
    await writeFile(join(dir, file), contents);
  }
  await git(dir, "add", ".");
  await git(dir, "-c", "user.email=fixture@example.test", "-c", "user.name=Fixture", "commit", "-qm", "Fixture");
  return { dir, head: (await git(dir, "rev-parse", "HEAD")).stdout.trim() };
}

test("O18-06 explicit preview, apply, mode change and removal preserve unrelated workflows", async (t) => {
  const root = await workspace(t);
  const existing = ".github/workflows/existing.yml";
  const existingText =
    "on: pull_request\njobs:\n  test:\n    runs-on: ubuntu-latest\n    steps:\n      - run: echo ok\n";
  const { dir } = await repository(root, "fixture", { [existing]: existingText });
  assert.match((await offing(dir, "init", "--ci", "observe", "--dry-run")).stdout, /fail-on-severity: none/u);
  await assert.rejects(readFile(join(dir, workflow)), { code: "ENOENT" });
  await offing(dir, "init", "--ci", "observe", "--yes");
  assert.match(await readFile(join(dir, workflow), "utf8"), /mode: diff/u);
  assert.match((await offing(dir, "init", "--ci", "observe", "--yes")).stdout, /already matches/u);
  await offing(dir, "init", "--ci", "enforce", "--yes");
  assert.match(await readFile(join(dir, workflow), "utf8"), /mode: scan/u);
  const owned = await readFile(join(dir, workflow), "utf8");
  await writeFile(join(dir, workflow), owned + "# manual edit\n");
  await assert.rejects(offing(dir, "init", "--ci", "remove", "--yes"), { code: 1 });
  await writeFile(join(dir, workflow), owned);
  await offing(dir, "init", "--ci", "remove", "--yes");
  await assert.rejects(readFile(join(dir, workflow)), { code: "ENOENT" });
  assert.equal(await readFile(join(dir, existing), "utf8"), existingText);
});

test("O18-07 produces Git-applicable artifacts from the immutable base and respects contributor restrictions", async (t) => {
  const root = await workspace(t);
  const repo = await repository(root, "eligible", { "package.json": manifest });
  const one = join(root, "one");
  const two = join(root, "two");
  await writeFile(join(repo.dir, "package.json"), '{"name":"uncommitted-change"}\n');
  await offing(repo.dir, "setup", ".", "--proposal", "--output", one);
  await offing(repo.dir, "setup", ".", "--proposal", "--output", two);
  const files = await readdir(one);
  assert.deepEqual(files, ["benchmark.json", "findings.md", "pull-request.md", "validation.json", "workflow.patch"]);
  for (const file of files)
    assert.equal(await readFile(join(one, file), "utf8"), await readFile(join(two, file), "utf8"));
  assert.match(await readFile(join(one, "validation.json"), "utf8"), new RegExp(repo.head));
  await git(repo.dir, "apply", "--check", join(one, "workflow.patch"));
  const denied = await repository(root, "denied", {
    "package.json": manifest,
    "CONTRIBUTING.md": "Do not submit automated pull requests.\n",
  });
  const out = join(root, "denied-artifacts");
  await offing(denied.dir, "setup", ".", "--proposal", "--output", out);
  assert.deepEqual(await readdir(out), ["decision.json"]);
  assert.match(await readFile(join(out, "decision.json"), "utf8"), /"status": "refused"/u);
});

test("O18-08 plans pinned and organization inputs, halts on a stale wave, resumes and rolls back only managed changes", async (t) => {
  const root = await workspace(t);
  const reusable = ".github/workflows/shared.yml";
  const template = await repository(root, "central", {
    [reusable]:
      "on:\n  workflow_call:\n    inputs:\n      mode:\n        type: string\n      fail-on-severity:\n        type: string\njobs:\n  scan:\n    steps:\n      - uses: velella-sh/offing@d2b8f705353ef7b9d64d9c03c4b43c4c8c9009cf\n",
  });
  const ref = `org/central/${reusable}@${template.head}`;
  const caller = `on: pull_request\njobs:\n  scan:\n    uses: ${ref}\n`;
  const a = await repository(root, "a", { "package.json": manifest });
  const b = await repository(root, "b", { "package.json": manifest });
  const c = await repository(root, "c", { [workflow]: caller });
  const d = await repository(root, "d", { [workflow]: caller });
  const map = join(root, "checkouts.json");
  const pins = join(root, "pins.txt");
  const plan = join(root, "plan.json");
  const journal = join(root, "journal.json");
  await writeFile(
    map,
    JSON.stringify({ "org/a": a.dir, "org/b": b.dir, "org/c": c.dir, "org/d": d.dir, "org/central": template.dir }),
  );
  await writeFile(
    pins,
    [
      ...[a, b, c, d].map(({ head }, index) => `github/org/${"abcd"[index]}@${head}`),
      `github/org/inaccessible@${a.head}`,
    ].join("\n"),
  );
  const options = [
    "--adoption-plan",
    "--json",
    "--rollout-checkouts",
    map,
    "--rollout-template",
    ref,
    "--rollout-wave",
    "1",
  ];
  const pinned = await offing(root, "fleet", "--repos", pins, ...options);
  const parsed: unknown = JSON.parse(pinned.stdout);
  const schema: unknown = JSON.parse(await readFile(resolve("schemas/adoption-plan.v1.schema.json"), "utf8"));
  assert.ok(typeof schema === "object" && schema !== null);
  const validator = new Ajv2020({ strict: false }).compile(schema);
  assert.equal(validator(parsed), true, JSON.stringify(validator.errors));
  assert.match(pinned.stdout, /"unknown": 1/u);
  assert.match(pinned.stdout, /"centralTemplate":/u);
  assert.match(pinned.stdout, /"callers":\s*\[\s*"org\/c",\s*"org\/d"/u);
  const organization = await offing(root, "fleet", "org", ...options);
  assert.match(organization.stdout, /"namespace"|offing.adoption-plan.v1/u);
  await writeFile(plan, pinned.stdout);
  const apply = ["fleet", "--rollout-apply", plan, "--rollout-checkouts", map, "--rollout-journal", journal];
  await git(
    b.dir,
    "-c",
    "user.email=fixture@example.test",
    "-c",
    "user.name=Fixture",
    "commit",
    "--allow-empty",
    "-qm",
    "Moving head",
  );
  await assert.rejects(offing(root, ...apply), (error) => {
    assert.ok(typeof error === "object" && error !== null && "stdout" in error);
    return typeof error.stdout === "string" && error.stdout.includes("checkout base moved");
  });
  assert.ok((await readFile(join(a.dir, workflow), "utf8")).includes(ref));
  await assert.rejects(readFile(join(b.dir, workflow)), { code: "ENOENT" });
  await git(b.dir, "reset", "--soft", b.head);
  await offing(root, ...apply);
  await offing(root, ...apply);
  assert.ok((await readFile(join(b.dir, workflow), "utf8")).includes(ref));
  await writeFile(join(a.dir, "manual.txt"), "preserve\n");
  await offing(root, "fleet", "--rollout-rollback", plan, "--rollout-checkouts", map, "--rollout-journal", journal);
  await assert.rejects(readFile(join(a.dir, workflow)), { code: "ENOENT" });
  assert.equal(await readFile(join(a.dir, "manual.txt"), "utf8"), "preserve\n");
  assert.equal(await readFile(join(c.dir, workflow), "utf8"), caller);
});

test("O18-02 and O18-03 report original lines while historical and unsupported examples stay distinct", async (t) => {
  const root = await workspace(t);
  const markdown =
    "## Current\n\nUse `npm install request@2.88.2`.\n\n~~~unknown\nuntouched\n~~~\n\n## Historical\n\nUse `npm install request@2.88.2`.\n";
  await writeFile(join(root, "AGENTS.md"), markdown);
  const audit = await offing(root, "scan", ".", "--instructions", "--json");
  assert.match(audit.stdout, /"status": "finding"/u);
  assert.match(audit.stdout, /"status": "historical"/u);
  const file = await offing(root, "check-snippet", "--markdown", "AGENTS.md", "--json");
  const pipe = spawnSync(process.execPath, [cli, "check-snippet", "--markdown", "-", "--json"], {
    cwd: root,
    input: markdown,
    encoding: "utf8",
  });
  assert.equal(pipe.status, 0, pipe.stderr);
  assert.equal(pipe.stdout, file.stdout);
  const formatted = await offing(root, "check-snippet", "--markdown", "AGENTS.md");
  assert.match(formatted.stdout, /Block 1 · Line 3/u);
  assert.match(formatted.stdout, /unsupported/u);
  assert.doesNotMatch(formatted.stdout, /npm install|untouched/u);
});

test("O18-04 and O18-05 isolate opt-in hook evidence, deduplicate deliveries, and report consistent counts", async (t) => {
  const root = await workspace(t);
  const files = { Dockerfile: "FROM node:16-alpine\n" };
  const first = await repository(root, "memory-a", files);
  const second = await repository(root, "memory-b", files);
  await offing(first.dir, "init", "--memory", "enable", "--dry-run");
  await assert.rejects(readdir(join(first.dir, ".git", "offing-memory-v1")), { code: "ENOENT" });
  await offing(first.dir, "init", "--memory", "enable", "--yes");
  await offing(second.dir, "init", "--memory", "enable", "--yes");
  const hook = (dir: string, session: string, event: string) => {
    const input = JSON.stringify({
      cwd: dir,
      session_id: session,
      tool_use_id: event,
      tool_name: "Edit",
      tool_input: { file_path: "Dockerfile" },
    });
    const output = spawnSync(process.execPath, [cli, "hook", "codex", "--fail-on", "info"], {
      cwd: dir,
      input,
      encoding: "utf8",
    });
    assert.equal(output.status, 0, output.stderr);
  };
  hook(first.dir, "session-a", "one");
  hook(first.dir, "session-a", "one");
  hook(first.dir, "session-a", "two");
  hook(first.dir, "session-b", "three");
  hook(second.dir, "session-a", "one");
  const json = await offing(first.dir, "usage", "--session", "session-a", "--json");
  assert.match(json.stdout, /"recorded": 2/u);
  assert.match(json.stdout, /"count": 2/u);
  assert.doesNotMatch(json.stdout, /Dockerfile|session-a|node:16/u);
  const other = await offing(second.dir, "usage", "--session", "session-a", "--json");
  assert.match(other.stdout, /"recorded": 1/u);
  assert.match(other.stdout, /"recurring": \[\]/u);
  const markdown = await offing(first.dir, "usage", "--session", "session-a", "--format", "markdown");
  const svg = await offing(first.dir, "usage", "--session", "session-a", "--format", "svg");
  assert.match(markdown.stdout, /Recorded events: 2/u);
  assert.match(svg.stdout, /^<svg.+\n/u);
  assert.match(svg.stdout, /Recorded events: 2/u);
  await offing(second.dir, "init", "--memory", "clear", "--yes");
  assert.equal((await offing(first.dir, "usage", "--session", "session-a", "--json")).stdout, json.stdout);
});
