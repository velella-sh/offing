import { readFile } from "node:fs/promises";

import type { DetectorUnclassifiedReference } from "../../sdk.js";
import { sourceFileEntries } from "../../source-files.js";
import { collectPyprojectDependencies, collectPyprojectRuntime } from "./parse-pyproject.js";
import { scriptBlock, scriptToml } from "./script-block.js";
import { parseTomlDocument } from "./shared.js";
import type { ProjectScan } from "./types.js";

const SKIPPED = /(?:^|\/)(?:fixtures|__fixtures__|testdata|vendor)\//;

/** Each script with a PEP 723 block, as its own dependency scope; `directory` is the script's path. */
export async function scanScripts(root: string, unclassified: DetectorUnclassifiedReference[]): Promise<ProjectScan[]> {
  const scripts: ProjectScan[] = [];
  for await (const file of sourceFileEntries(root, { include: (language) => language === "python" })) {
    if (SKIPPED.test(file.path)) continue;
    const contents = await readFile(file.absolutePath, "utf8").catch(() => "");
    const block = contents.includes("# /// script") ? scriptBlock(contents) : undefined;
    if (!block) continue;
    const toml = scriptToml(block);
    const project = parseTomlDocument(toml);
    if (!project) {
      const location = { path: file.path, line: (block[0]?.index ?? 0) + 1 };
      unclassified.push({ component: "script", reference: file.path, reason: "the metadata is not TOML", location });
      continue;
    }
    const scan: ProjectScan = { directory: file.path, declarations: [], dependencies: new Map(), resolved: new Map() };
    scan.declarations = collectPyprojectRuntime(file.absolutePath, toml, { project });
    collectPyprojectDependencies(file.absolutePath, toml, { project }, scan.dependencies, scan.resolved);
    scripts.push(scan);
  }
  // The walk order is the filesystem's; findings must not depend on it.
  return scripts.sort((left, right) => left.directory.localeCompare(right.directory));
}
