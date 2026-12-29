import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtemp, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";
import { Ajv2020 } from "ajv/dist/2020.js";

const cli = process.env.OFFING_ANSWER_CHECK_CLI ?? resolve("dist/src/cli.js");
const mixed = (await readFile("tests/fixtures/ai-answer-check-03d/mixed.md", "utf8")).replaceAll("\n", "\r\n");

function run(args: string[], cwd = process.cwd(), input = "") {
  return spawnSync(process.execPath, [cli, ...args], {
    cwd,
    input,
    encoding: "utf8",
    env: { ...process.env, OFFING_DATA_VERSION: "bundled" },
  });
}

test("Markdown file and stdin produce identical schema-valid results, and input is inert", async (t) => {
  const cwd = await mkdtemp(join(tmpdir(), "offing-answer-check-"));
  t.after(() => rm(cwd, { force: true, recursive: true }));
  await writeFile(join(cwd, "answer.md"), mixed);
  for (const flags of [[], ["--json"]]) {
    const file = run(["check-snippet", "--markdown", "answer.md", ...flags], cwd);
    const pipe = run(["check-snippet", "--markdown", "-", ...flags], cwd, mixed);
    assert.equal(file.status, 0, file.stderr);
    assert.equal(pipe.status, 0, pipe.stderr);
    assert.equal(file.stdout, pipe.stdout);
    if (!flags.length) assert.match(file.stdout, /Line 20 .*unsupported-language/);
  }
  const { stdout } = run(["check-snippet", "--markdown", "-", "--json"], cwd, mixed);
  const schema = JSON.parse(await readFile("schemas/answer-check.v1.schema.json", "utf8"));
  const scanSchema = JSON.parse(await readFile("schemas/scan.v1.schema.json", "utf8"));
  const ajv = new Ajv2020({ strict: false, validateFormats: false }).addSchema(scanSchema);
  const validate = ajv.compile(schema);
  assert.ok(validate(JSON.parse(stdout)), JSON.stringify(validate.errors));
  assert.deepEqual(await readdir(cwd), ["answer.md"]);
  assert.equal(await readFile(join(cwd, "answer.md"), "utf8"), mixed);
});

test("help, usage failures and the block limit are public CLI behavior", () => {
  assert.match(run(["--help", "--all"]).stdout, /check-snippet --markdown <file\|->/);
  for (const args of [["--markdown"], ["--markdown", "-", "--path", "Dockerfile"], ["--markdown", "missing.md"]]) {
    assert.equal(run(["check-snippet", ...args]).status, 2, args.join(" "));
  }
  const result = run(["check-snippet", "--markdown", "-", "--json"], undefined, "```text\nx\n```\n".repeat(101));
  assert.equal(result.status, 3, result.stderr);
  assert.equal(JSON.parse(result.stdout).blocks.length, 100);
  assert.equal(JSON.parse(result.stdout).truncated, "block-limit");
  const oversized = run(["check-snippet", "--markdown", "-"], undefined, "x".repeat(1_000_001));
  assert.equal(oversized.status, 2, oversized.stderr);
  assert.match(oversized.stderr, /exceeds 1,000,000 bytes/);
});
