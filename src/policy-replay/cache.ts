import { createHash, randomUUID } from "node:crypto";
import { mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { ReplayProvenance, ReplayRevisions } from "./contracts.js";

export interface ReplayScanCache<Scan> {
  get(key: string): Scan | undefined;
  set(key: string, value: Scan): void;
}

export function replayScanKey(revisions: ReplayRevisions, provenance: ReplayProvenance): string {
  return JSON.stringify([
    "offing-replay-scan-v1",
    revisions.base,
    revisions.head,
    provenance.evaluatedAt,
    provenance.engineVersion,
    provenance.ebbDataVersion,
    provenance.scanConfigDigest,
    provenance.baselineDigest,
    provenance.policyDigest,
  ]);
}

export function diskReplayCache<Scan>(
  directory: string,
  valid: (value: unknown) => value is Scan,
): ReplayScanCache<Scan> {
  const file = (key: string) => join(directory, `${createHash("sha256").update(key).digest("hex")}.json`);
  return {
    get(key) {
      try {
        const value: unknown = JSON.parse(readFileSync(file(key), "utf8"));
        return valid(value) ? value : undefined;
      } catch {
        return undefined;
      }
    },
    set(key, value) {
      const temporary = `${file(key)}.${randomUUID()}.tmp`;
      try {
        mkdirSync(directory, { recursive: true, mode: 0o700 });
        writeFileSync(temporary, JSON.stringify(value), { flag: "wx", mode: 0o600 });
        renameSync(temporary, file(key));
      } catch {
        try {
          rmSync(temporary, { force: true });
        } catch {
          /* The cache is optional. */
        }
      }
    },
  };
}
