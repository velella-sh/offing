import { execFile } from "node:child_process";
import { cp, mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import process from "node:process";
import { promisify } from "node:util";

import type { ScanResult } from "../domain.js";
import { renderPatches } from "../fix/render-patches.js";
import type { FilePatch } from "../fix/types.js";
import { compareTargetOutcomes, type TargetOutcomes } from "./outcomes.js";
import type { FixTarget } from "./targets.js";

const execute = promisify(execFile);

export type FixEvaluation =
  | { status: "unavailable"; reason: "snapshot-or-scan-failed" | "incomplete-scan" }
  | { status: "evaluated"; outcomes: TargetOutcomes; repeatable: boolean };

type Scan = (root: string) => Promise<ScanResult>;

function signature(scan: ScanResult): string {
  return JSON.stringify(scan.findings.map((finding) => JSON.stringify(finding)).sort());
}

async function scanPatch(root: string, patches: readonly FilePatch[], scan: Scan): Promise<ScanResult> {
  const temporary = await mkdtemp(join(tmpdir(), "offing-fix-verify-"));
  const copy = join(temporary, "tree");
  try {
    await cp(root, copy, {
      recursive: true,
      verbatimSymlinks: true,
      filter: (source) => ![".git", "node_modules"].includes(basename(source)),
    });
    if (patches.length > 0) {
      // Clear inherited Git repository overrides so application stays inside the temporary tree.
      const env = Object.fromEntries(Object.entries(process.env).filter(([name]) => !name.startsWith("GIT_")));
      const child = execute("git", ["apply", "--whitespace=nowarn", "-"], { cwd: copy, env });
      child.child.stdin?.on("error", () => {});
      child.child.stdin?.end(renderPatches([...patches]));
      await child;
    }
    return await scan(copy);
  } finally {
    await rm(temporary, { recursive: true, force: true });
  }
}

function incomplete(result: ScanResult, before: ScanResult): boolean {
  return (
    Boolean(result.coverage?.truncated) ||
    result.diagnostics.length > 0 ||
    result.data?.version !== before.data?.version ||
    result.data?.source !== before.data?.source
  );
}

export async function evaluateFix(
  before: ScanResult,
  targets: readonly FixTarget[],
  patches: readonly FilePatch[],
  scan: Scan,
): Promise<FixEvaluation> {
  try {
    const first = await scanPatch(before.root, patches, scan);
    const second = await scanPatch(before.root, patches, scan);
    if ([before, first, second].some((result) => incomplete(result, before))) {
      return { status: "unavailable", reason: "incomplete-scan" };
    }
    return {
      status: "evaluated",
      outcomes: compareTargetOutcomes(targets, before.findings, first.findings),
      repeatable: signature(first) === signature(second),
    };
  } catch {
    return { status: "unavailable", reason: "snapshot-or-scan-failed" };
  }
}
