import { join, resolve } from "node:path";

import type { ScanFileSystem } from "../file-system.js";
import { nodeFileSystem } from "../node-file-system.js";
import { childPosixPath } from "../paths.js";
import { ignoredDirectories, languageFor, maximumFileBytes } from "../source-files.js";

/** Files that can name a package although no usage matcher reads them. */
const extraFiles = /(?:\.(?:vue|svelte|astro)|^\.(?:eslintrc|babelrc|postcssrc|mocharc|swcrc))$/u;
const lockFiles = /(?:^package-lock\.json|^npm-shrinkwrap\.json|^pnpm-lock\.yaml|\.lock)$/u;
const declarations = [
  "dependencies",
  "devDependencies",
  "optionalDependencies",
  "peerDependencies",
  "bundleDependencies",
  "bundledDependencies",
  "resolutions",
  "overrides",
  "pnpm",
];

/** The text of a file that can use a package: a manifest minus what only declares it, with its scripts unquoted. */
function usageText(name: string, contents: string): string {
  if (name !== "package.json") return contents;
  try {
    const parsed: unknown = JSON.parse(contents);
    if (typeof parsed !== "object" || parsed === null) return "";
    const manifest = Object.fromEntries(Object.entries(parsed).filter(([section]) => !declarations.includes(section)));
    const declared: unknown = manifest.scripts;
    const scripts = typeof declared === "object" && declared !== null ? Object.values(declared) : [];
    return `${JSON.stringify(manifest)}\n${scripts.map((script) => `" ${String(script)} "`).join("\n")}`;
  } catch {
    return "";
  }
}

/**
 * A quoted `name` or `name/subpath`, or the name as a word of a YAML value or an npm script. It over-counts on purpose:
 * a mention keeps a finding in the report, so a doubt never hides one.
 */
function mentionPattern(packageName: string, file: string): RegExp {
  const name = packageName.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const quoted = `["'\`]${name}(?:["'\`]|/)`;
  const word = `(?<![\\w@.-])${name}(?![\\w.-])`;
  if (file === "package.json") return new RegExp(`${quoted}|^" [^\\n]*${word}[^\\n]* "$`, "mu");
  return new RegExp(/\.ya?ml$/u.test(file) ? word : quoted, "u");
}

interface Mention {
  location: { path: string };
}

/** For each of these packages, the source and configuration files under `root` that name it. */
export async function packageMentions(
  root: string,
  names: ReadonlySet<string>,
  fileSystem: ScanFileSystem = nodeFileSystem,
): Promise<Map<string, Mention[]>> {
  const mentions = new Map<string, Mention[]>([...names].map((name) => [name, []]));
  const directories = [""];
  while (names.size > 0 && directories.length > 0) {
    const directory = directories.pop() ?? "";
    for (const entry of await fileSystem.readDirectory(join(resolve(root), directory)).catch(() => [])) {
      const path = childPosixPath(directory, entry.name);
      if (entry.isDirectory()) {
        if (!ignoredDirectories.has(entry.name)) directories.push(path);
        continue;
      }
      const readable = languageFor(entry.name) !== undefined || extraFiles.test(entry.name);
      if (!entry.isFile() || !readable || lockFiles.test(entry.name)) continue;
      const absolute = join(resolve(root), path);
      if ((await fileSystem.size(absolute)) > maximumFileBytes) continue;
      const text = usageText(entry.name, await fileSystem.readText(absolute));
      for (const [name, found] of mentions)
        if (mentionPattern(name, entry.name).test(text)) found.push({ location: { path } });
    }
  }
  return mentions;
}
