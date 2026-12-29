import { mkdir, readdir, readFile, rm, stat, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";

import type { Finding } from "../domain.js";
import { digest } from "./events.js";
import { memoryDirectory, retentionMs, type StoreOptions } from "./store.js";

/** The files one hook run scanned after an edit, and everything the scan found, at any severity. */
export interface HookScan {
  readonly files: readonly string[];
  readonly findings: readonly Finding[];
}

/**
 * Keeps one empty-handed marker per (session, file, rule) still rejected, named by digests only, and returns the
 * rules whose last rejected file in this session was just scanned without them. One file per marker, so
 * concurrent hooks never overwrite one another.
 */
export async function settleRejections(
  root: string,
  sessionId: string,
  rejected: readonly Finding[],
  scan: HookScan | undefined,
  options: StoreOptions = {},
): Promise<string[]> {
  const env = options.env ?? process.env;
  const directory = join(memoryDirectory(root, env), "pending");
  await mkdir(directory, { recursive: true, mode: 0o700 });
  const session = digest(sessionId);
  const fileKey = (file: string): string => [session, digest(resolve(root, file))].join(".");

  const oldest = (options.now ?? new Date()).getTime() - retentionMs(env);
  for (const name of await readdir(directory)) {
    const file = join(directory, name);
    const info = await stat(file).catch(() => undefined);
    if (info && info.mtimeMs < oldest) await rm(file, { force: true });
  }

  for (const { ruleId, location } of rejected) {
    await writeFile(join(directory, `${fileKey(location.path)}.${digest(ruleId)}`), ruleId, { mode: 0o600 });
  }

  const cleared = new Set<string>();
  const names = await readdir(directory);
  // shortcut: a file the detectors cannot parse reports nothing and reads as clean; needs parse errors from scans.
  for (const path of scan?.files ?? []) {
    const present = new Set(
      scan?.findings.filter((finding) => finding.location.path === path).map((finding) => digest(finding.ruleId)),
    );
    for (const name of names.filter((entry) => entry.startsWith(`${fileKey(path)}.`))) {
      if (present.has(name.slice(-64))) continue;
      const ruleId = await readFile(join(directory, name), "utf8").catch(() => undefined);
      await rm(join(directory, name), { force: true });
      if (ruleId !== undefined) cleared.add(ruleId);
    }
  }

  const left = (await readdir(directory)).filter((name) => name.startsWith(`${session}.`));
  return [...cleared].filter((ruleId) => !left.some((name) => name.endsWith(`.${digest(ruleId)}`))).sort();
}
