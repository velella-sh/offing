import type { Dirent } from "node:fs";
import { lstat, readdir, realpath } from "node:fs/promises";
import { join } from "node:path";
import { CONFIG_FILE_NAME, matchesIgnorePattern, validateConfig } from "../config.js";
import { childPosixPath } from "../paths.js";
import { readRunnerText } from "../test-runners/files.js";
import { SKIPPED_DIRECTORIES } from "../workspaces.js";

type Family = "agents" | "claude" | "skill" | "cursor" | "copilot";
export type InputIssue = {
  path: string;
  reason: "symlink" | "unsupported-format" | "unreadable" | "discovery-limit" | "invalid-ignore-config";
};
type Candidate = { path: string; family: Family };

const maxEntries = 20_000;
const maxFiles = 200;
const skipped = new Set([...SKIPPED_DIRECTORIES, "bower_components", ".svn"]);
const names = new Map<string, Family>([
  ["AGENTS.md", "agents"],
  ["CLAUDE.md", "claude"],
  ["SKILL.md", "skill"],
]);

function instructionFamily(path: string, name: string): Family | undefined {
  if (/(?:^|\/)\.cursor\/rules\/.+/.test(path)) return "cursor";
  if (/(?:^|\/)\.github\/copilot-instructions\.md$/.test(path)) return "copilot";
  return names.get(name);
}

async function ignores(directory: string, prefix: string, issues: InputIssue[]): Promise<string[]> {
  const file = join(directory, CONFIG_FILE_NAME);
  const info = await lstat(file).catch((error: NodeJS.ErrnoException) => {
    if (error.code === "ENOENT") return undefined;
    throw error;
  });
  if (!info) return [];
  try {
    const content = info.isFile() ? await readRunnerText(file, 64_000) : undefined;
    if (content === undefined) throw new Error("Unreadable ignore configuration.");
    return validateConfig(JSON.parse(content)).ignore ?? [];
  } catch {
    issues.push({ path: childPosixPath(prefix, CONFIG_FILE_NAME), reason: "invalid-ignore-config" });
    return [];
  }
}

interface IgnoreScope {
  prefix: number;
  patterns: string[];
}

function isIgnored(path: string, scopes: readonly IgnoreScope[]): boolean {
  return scopes.some(({ prefix, patterns }) => matchesIgnorePattern(patterns, path.slice(prefix)));
}

class InstructionDiscovery {
  readonly candidates: Candidate[] = [];
  readonly issues: InputIssue[] = [];
  private entries = 0;
  private exhausted = false;

  async walk(directory: string, prefix = "", inherited: readonly IgnoreScope[] = []): Promise<void> {
    let entries;
    let patterns;
    try {
      entries = await readdir(directory, { withFileTypes: true });
      patterns = await ignores(directory, prefix, this.issues);
    } catch {
      this.issues.push({ path: prefix || ".", reason: "unreadable" });
      return;
    }
    const scopes = patterns.length ? [...inherited, { prefix: prefix ? prefix.length + 1 : 0, patterns }] : inherited;
    entries.sort((a, b) => (a.name < b.name ? -1 : a.name === b.name ? 0 : 1));
    for (const entry of entries) {
      if (this.exhausted) return;
      if (++this.entries > maxEntries || this.candidates.length >= maxFiles) {
        this.issues.push({ path: prefix || ".", reason: "discovery-limit" });
        this.exhausted = true;
        return;
      }
      const path = childPosixPath(prefix, entry.name);
      if (isIgnored(entry.isDirectory() ? path + "/" : path, scopes)) continue;
      await this.visit(entry, directory, path, scopes);
    }
  }

  private async visit(entry: Dirent, directory: string, path: string, scopes: readonly IgnoreScope[]) {
    const family = instructionFamily(path, entry.name);
    if (entry.isDirectory()) {
      if (!skipped.has(entry.name)) await this.walk(join(directory, entry.name), path, scopes);
    } else if (entry.isSymbolicLink()) {
      this.issues.push({ path, reason: "symlink" });
    } else if (family) {
      if (!entry.isFile() || (family === "cursor" && !/\.(?:md|mdc)$/.test(entry.name))) {
        this.issues.push({ path, reason: "unsupported-format" });
      } else {
        this.candidates.push({ path, family });
      }
    }
  }
}

export async function discoverInstructions(target: string) {
  const root = await realpath(target);
  const scan = new InstructionDiscovery();
  await scan.walk(root);
  return { root, candidates: scan.candidates, issues: scan.issues };
}
