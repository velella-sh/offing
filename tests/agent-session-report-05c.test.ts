import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

import { Ajv2020 } from "ajv/dist/2020.js";

import { enableMemory, memoryDirectory, projectId } from "../src/agent-memory/store.js";
import type { AgentEvent } from "../src/agent-memory/events.js";
import { replayEvents } from "../src/agent-memory/replay.js";
import { runCli } from "./cli-runner.js";
import { fixtureEvents } from "./agent-session-report-fixture.js";

const schema = new Ajv2020({ strict: false }).compile(
  JSON.parse(readFileSync("schemas/session-report.v1.schema.json", "utf8")) as object,
);

test("usage --session reports two concurrent sessions in three formats (O18-05)", async (t) => {
  const root = await mkdtemp(join(tmpdir(), "offing-session-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  const env = { OFFING_DATA_DIR: join(root, "data"), OFFING_CACHE_DIR: join(root, "cache") };
  const now = new Date();
  const run = (...args: string[]) => runCli(["usage", ...args], { cwd: root, env: { ...process.env, ...env } });

  assert.equal((await run("--session", "a")).code, 2);
  await enableMemory(root, env);
  const at = (event: AgentEvent) => ({
    ...event,
    at: now.toISOString().slice(0, 11) + event.at.slice(11),
  });
  await replayEvents(root, fixtureEvents(projectId(root)).map(at), { env, now });

  for (const [session, remaining] of [
    ["a", 1],
    ["b", 1],
  ] as const) {
    const json = await run("--session", session, "--format", "json");
    assert.equal(json.code, 0, json.stderr);
    const report: unknown = JSON.parse(json.stdout);
    assert.ok(schema(report), JSON.stringify(schema.errors));
    assert.equal((await run("--session", session, "--json")).stdout, json.stdout);
    assert.match((await run("--session", session)).stdout, new RegExp(`Remaining findings \\| ${remaining} `));
    assert.match(
      (await run("--session", session, "--format", "svg")).stdout,
      new RegExp(`Remaining findings: ${remaining}<`),
    );
  }

  for (const args of [
    ["--format", "json"],
    ["--session", "a", "--format", "pdf"],
    ["--session", "a b"],
  ])
    assert.equal((await run(...args)).code, 2, args.join(" "));

  const events = join(memoryDirectory(root, env), "events");
  await rm(events, { recursive: true });
  await writeFile(events, "not a folder");
  const failed = await run("--session", "a");
  assert.notEqual(failed.code, 0);
  assert.equal(failed.stdout, "");
});
