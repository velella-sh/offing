import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { test } from "node:test";
import { Ajv2020 } from "ajv/dist/2020.js";

import { baseFiles, changes } from "../benchmarks/ci-incremental-review/fixtures.js";
import { runCiGate, type GateOptions } from "../src/ci-gate/index.js";
import { temporaryGitRepository } from "./helpers/incremental-repository.js";

async function changed(context: Parameters<typeof temporaryGitRepository>[0], name: string) {
  const repository = await temporaryGitRepository(context);
  const base = await repository.commit(baseFiles(3, 2));
  const head = await repository.commit(changes[name] ?? {});
  const options: GateOptions = {
    root: repository.root,
    event: { provider: "generic", event: "explicit", base: undefined, head: undefined },
    mode: "protect",
    base,
    head,
    today: "2026-12-30",
  };
  return { ...repository, base, head, options };
}

test("local and shared changes decide the same in full and incremental runs", async (context) => {
  const schema = JSON.parse(await readFile("schemas/ci-decision.v1.schema.json", "utf8")) as object;
  const validate = new Ajv2020({ strict: false }).compile(schema);
  for (const name of ["local", "shared-workflow", "composite"]) {
    const { options } = await changed(context, name);
    const full = (await runCiGate(options)).decision;
    const partial = (await runCiGate({ ...options, incremental: true })).decision;
    assert.ok(validate(partial), JSON.stringify(validate.errors));
    assert.equal(full.incremental, undefined, "the default output carries no incremental evidence");
    assert.equal(partial.incremental?.mode, "incremental", `${name}: ${partial.incremental?.reasons.join()}`);
    assert.deepEqual(
      [partial.status, partial.exitCode, partial.findings.introduced, partial.findings.resolved],
      [full.status, full.exitCode, full.findings.introduced, full.findings.resolved],
      name,
    );
    assert.ok(full.findings.introduced.length, `${name} introduces a finding, so parity is not vacuous`);
  }
});

test("an unrelated change, another mode and an unrecoverable base all say why", async (context) => {
  const { options, root, base, head } = await changed(context, "unrelated");
  const fallback = async (override: Partial<GateOptions>) =>
    (await runCiGate({ ...options, incremental: true, ...override })).decision;
  assert.deepEqual((await fallback({})).incremental?.reasons, ["outside-actions-graph"]);
  assert.deepEqual((await fallback({ mode: "enforce" })).incremental?.reasons, ["mode-needs-full-evidence"]);
  const lost = await fallback({ base: "1".repeat(40), historyDepth: 1 });
  assert.deepEqual([lost.status, lost.exitCode, lost.reason], ["inconclusive", 3, "base-unavailable"]);

  const cli = join(process.cwd(), "dist/src/cli.js");
  const output = execFileSync(
    process.execPath,
    [cli, "scan", ".", "--ci", "--ci-incremental", "--ci-mode", "observe", "--base", base, "--head", head, "--json"],
    { cwd: root, encoding: "utf8" },
  );
  assert.deepEqual(JSON.parse(output).incremental.mode, "full");
});
