import { cp, mkdtemp } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { restoreFixtureNames } from "../src/fixture-names.js";

/**
 * Copies a fixture tree into a temporary directory and restores the real names scanners must not see in the
 * repository (decision 0027). The caller adds `root` to the list its `after` hook removes.
 */
export async function copyFixtureTree(source: string, roots: string[], pathJsonWidth?: number): Promise<string> {
  const directory = await mkdtemp(join(tmpdir(), "offing-fixture-"));
  roots.push(directory);
  // Token-budget tests use the same JSON width even when the temp path or its escaped separators differ.
  const root =
    pathJsonWidth === undefined
      ? directory
      : join(directory, "x".repeat(pathJsonWidth - JSON.stringify(join(directory, "x")).length + 1));
  await cp(source, root, { recursive: true });
  await restoreFixtureNames(root);
  return root;
}
