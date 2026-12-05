import assert from "node:assert/strict";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { readLaunchGuideCommands, unaccountedLaunchGuideCommands } from "../tools/launch-guide-commands.js";

test("launch command discovery tracks guide sources and flags unknown examples", async (t) => {
  const docs = await mkdtemp(join(tmpdir(), "offing-docs-commands-"));
  t.after(() => rm(docs, { recursive: true, force: true }));
  await Promise.all(["guides", "launch"].map((section) => mkdir(join(docs, section))));

  const forecast = "offing forecast . --months 3";
  const unknown = "offing unexpected-command";
  const install = "npm install --global @velella/offing";
  await writeFile(
    join(docs, "launch", "forecast.md"),
    [
      "```bash",
      "# Local forecast",
      "offing forecast . \\",
      "  --months 3",
      unknown,
      "```",
      "",
      "````markdown",
      "```sh",
      "not a live example",
      "```",
      "````",
    ].join("\r\n"),
  );
  await writeFile(join(docs, "guides", "start.md"), ["```shell", forecast, install, "```", ""].join("\n"));

  const documented = readLaunchGuideCommands(docs);
  assert.deepEqual([...documented.keys()], [forecast, install, unknown]);
  assert.deepEqual([...(documented.get(forecast) ?? [])], ["guides/start.md", "launch/forecast.md"]);
  const skipped = new Map([[install, "modifies global packages"]]);
  assert.deepEqual(unaccountedLaunchGuideCommands(documented, new Set([forecast]), skipped), [
    `launch/forecast.md: ${unknown}`,
  ]);
});
