import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdir, mkdtemp, readFile, rm, symlink, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { test } from "node:test";
import { Ajv2020 } from "ajv/dist/2020.js";

import { AGENT_SECTION } from "../src/agent-instructions.js";
import { discoverInstructions } from "../src/instruction-audit/discover.js";
import type { InstructionReport } from "../src/instruction-audit/report.js";

const cli = resolve("dist/src/cli.js");
const example = [
  "## Install",
  "Use `npm install request@2.88.2`.",
  "",
  "## Historical",
  "Use `npm install request@2.88.2`.",
  "",
  "## Current",
  "Install a compatible npm dependency.",
  "",
  "~~~sh",
  "npm install unique-offing-no-data-example@1.2.3",
  "npm install request@2.88.2 && printf SENTINEL > sentinel.txt",
  "~~~",
].join("\r\n");

test("instruction audit finds five file families, preserves bytes and shares findings without excerpts", async (t) => {
  const temp = await mkdtemp(join(tmpdir(), "offing-instruction-audit-"));
  t.after(() => rm(temp, { recursive: true, force: true }));
  const root = join(temp, "project");
  const files = [
    ".cursor/rules/worker.mdc",
    ".github/copilot-instructions.md",
    "AGENTS.md",
    "nested/CLAUDE.md",
    "nested/SKILL.md",
  ];
  async function write(path: string, content: string) {
    await mkdir(dirname(join(root, path)), { recursive: true });
    await writeFile(join(root, path), content);
  }
  const sources = files.map((name) => {
    const prefix = name === "AGENTS.md" ? AGENT_SECTION + "\r\n" : "";
    return { name, content: prefix + example, line: prefix.split(/\r?\n/).length + 1 };
  });
  await Promise.all(sources.map(({ name, content }) => write(name, content)));
  await write(".offing.json", JSON.stringify({ ignore: ["ignored/"] }));
  await write("nested/.offing.json", JSON.stringify({ ignore: ["/excluded/"] }));
  for (const path of ["ignored/AGENTS.md", "nested/excluded/AGENTS.md", "vendor/AGENTS.md", "node_modules/AGENTS.md"]) {
    await write(path, example);
  }
  await write(".cursor/rules/notes.txt", example);
  const external = join(temp, "external");
  await mkdir(external);
  await writeFile(join(external, "AGENTS.md"), example);
  await symlink(external, join(root, "external"), "dir");
  await symlink(join(external, "AGENTS.md"), join(root, "CLAUDE.md"), "file");

  const discovered = await discoverInstructions(root);
  assert.deepEqual(discovered.candidates.map(({ path }) => path).sort(), files);
  assert.deepEqual(discovered.issues.map(({ reason }) => reason).sort(), ["symlink", "symlink", "unsupported-format"]);

  const run = (format: string) =>
    spawnSync(process.execPath, [cli, "scan", ".", "--instructions", "--format", format], {
      cwd: root,
      encoding: "utf8",
    });
  const result = run("json");
  assert.equal(result.status, 0, result.stderr);
  const report = JSON.parse(result.stdout) as InstructionReport;
  const schema = JSON.parse(await readFile("schemas/instruction-audit.v1.schema.json", "utf8"));
  const validate = new Ajv2020().compile(schema);
  assert.ok(validate(report), JSON.stringify(validate.errors));
  const findings = report.evidence.filter(({ status }) => status === "finding");
  assert.equal(findings.length, files.length);
  for (const source of sources) {
    const match = findings.find(({ path }) => path === source.name);
    assert.equal(match?.line, source.line);
    assert.ok(match?.source?.url);
    assert.deepEqual(await readFile(join(root, source.name)), Buffer.from(source.content));
  }
  assert.equal(report.evidence.filter(({ status }) => status === "historical").length, files.length);
  assert.equal(report.evidence.filter(({ status }) => status === "no-data").length, files.length);
  assert.equal(report.evidence.filter(({ status }) => status === "unknown").length, files.length * 2);
  assert.equal(run("json").stdout, result.stdout);
  const markdown = run("markdown");
  assert.equal(markdown.status, 0, markdown.stderr);
  for (const finding of findings) assert.ok(markdown.stdout.includes(`${finding.path}:${finding.line}`));
  assert.doesNotMatch(result.stdout + markdown.stdout, /SENTINEL|unique-offing-no-data-example|npm install/);
  await assert.rejects(readFile(join(root, "sentinel.txt")));
});

test("the public scan refuses mixing instruction audit and a CI gate", () => {
  const result = spawnSync(process.execPath, [cli, "scan", ".", "--instructions", "--ci", "--json"], {
    encoding: "utf8",
  });
  assert.equal(result.status, 2);
});
