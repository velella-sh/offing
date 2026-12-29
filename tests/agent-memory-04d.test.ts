import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

import { hookResponse } from "../src/agent-hooks/command.js";
import { claudeCodeAdapter } from "../src/agent-hooks/claude-code.js";
import { MEMORY_BEGIN, clearAgentMemory, memoryInstructions } from "../src/agent-memory/init-handlers.js";
import { enableMemory, memoryDirectory, readEvents } from "../src/agent-memory/store.js";
import { bundledRules } from "../src/ebb-data.js";
import type { Finding } from "../src/domain.js";

test("hooks record for opted-in projects only and answer the same with a broken store", async (t) => {
  const root = await mkdtemp(join(tmpdir(), "offing-memory-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  const env = { OFFING_DATA_DIR: join(root, "data") };
  const [rule] = await bundledRules();
  assert.ok(rule);
  const finding: Finding = {
    id: `${rule.id}:package.json:1`,
    ruleId: rule.id,
    detector: "test",
    title: rule.title,
    summary: "",
    severity: "critical",
    confidence: "exact",
    location: { path: "package.json", line: 1 },
    sources: rule.sources,
  };
  const edit = (session: string) =>
    hookResponse(
      ["claude-code"],
      JSON.stringify({
        cwd: root,
        session_id: session,
        tool_name: "Write",
        tool_input: { file_path: join(root, "package.json") },
      }),
      { adapters: [claudeCodeAdapter], env, scan: async () => ({ findings: [finding] }) },
    );

  const disabled = await edit("s1");
  assert.equal(disabled.exitCode, 2);
  assert.equal((await readEvents(root, { env })).events.length, 0);
  assert.equal(await memoryInstructions({ root, dryRun: true, env }), undefined);

  await enableMemory(root, env);
  assert.deepEqual(await edit("s1"), disabled);
  await edit("s1");
  await edit("s2");
  assert.equal((await readEvents(root, { env })).events.length, 2);

  await writeFile(join(root, "AGENTS.md"), "# Mine\n");
  const preview = await memoryInstructions({ root, dryRun: true, env });
  assert.equal(preview?.suggestions[0]?.ruleId, rule.id);
  assert.equal(await readFile(join(root, "AGENTS.md"), "utf8"), "# Mine\n");
  await memoryInstructions({ root, dryRun: false, env });
  const written = await readFile(join(root, "AGENTS.md"), "utf8");
  assert.ok(written.startsWith("# Mine\n") && written.includes(MEMORY_BEGIN) && written.includes(rule.id));

  const events = join(memoryDirectory(root, env), "events");
  await rm(events, { recursive: true });
  await writeFile(events, "not a folder");
  assert.deepEqual(await edit("s3"), disabled);

  await clearAgentMemory(root, false, env);
  await mkdir(env.OFFING_DATA_DIR, { recursive: true });
  assert.equal((await readEvents(root, { env })).events.length, 0);
});
