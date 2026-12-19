import { cp, mkdir, readdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { parseRegistry } from "../src/parse-registry.js";

/** Bundle builders and scaffold tests need editable registry files. */
export async function copyRegistry(root: string): Promise<void> {
  const source = "node_modules/@velella/ebb/registry";
  const target = join(root, "registry");
  await mkdir(target, { recursive: true });
  for (const name of await readdir(source)) {
    if (!name.endsWith(".json")) {
      await cp(join(source, name), join(target, name), { recursive: true });
      continue;
    }
    const registry = parseRegistry(await readFile(join(source, name), "utf8"));
    await writeFile(join(target, name), JSON.stringify(registry));
  }
}
