/**
 * Full against incremental evaluation on the fixtures: `npm run build`, then
 * `node dist/benchmarks/ci-incremental-review/run.js [--sources N] [--workflows N] [--repetitions N]`.
 *
 * Cold: a new process. Warm: a second evaluation in that process. Percentile: nearest-rank p95.
 */
import { execFileSync } from "node:child_process";
import { mkdir, mkdtemp, readdir, rm, stat, writeFile } from "node:fs/promises";
import { cpus, tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { isDeepStrictEqual, parseArgs } from "node:util";

import { runCiGate } from "../../src/ci-gate/index.js";
import { baseFiles, changes } from "./fixtures.js";

interface Size {
  sources: number;
  workflows: number;
  repetitions: number;
}

interface Sample {
  checkoutMs: number;
  scanMs: number;
  jobMs: number;
}

const targets = { warmMs: 2000, coldMs: 10_000 };
const script = fileURLToPath(import.meta.url);

function git(root: string, ...args: string[]): string {
  const identity = ["-c", "user.name=bench", "-c", "user.email=bench@example.com", "-c", "commit.gpgsign=false"];
  return execFileSync("git", [...identity, ...args], { cwd: root, encoding: "utf8", stdio: "pipe" }).trim();
}

async function commit(root: string, files: Record<string, string>): Promise<string> {
  for (const [path, contents] of Object.entries(files)) {
    await mkdir(dirname(join(root, path)), { recursive: true });
    await writeFile(join(root, path), contents);
  }
  git(root, "add", "-A");
  git(root, "commit", "-qm", "change");
  return git(root, "rev-parse", "HEAD");
}

/** Bytes of the object store: what a clone had to transfer. */
async function objectBytes(root: string): Promise<number> {
  const directory = join(root, ".git", "objects");
  const entries = await readdir(directory, { recursive: true, withFileTypes: true });
  const sizes = await Promise.all(
    entries
      .filter((entry) => entry.isFile())
      .map(async (entry) => (await stat(join(entry.parentPath, entry.name))).size),
  );
  return sizes.reduce((total, size) => total + size, 0);
}

async function decide(root: string, base: string, head: string, incremental: boolean) {
  const started = performance.now();
  const { decision } = await runCiGate({
    root,
    base,
    head,
    incremental,
    mode: "protect",
    today: "2026-12-30",
    historyDepth: 1,
    event: { provider: "generic", event: "explicit", base: undefined, head: undefined },
  });
  return { decision, scanMs: performance.now() - started };
}

/** One CI job: clone at depth 1, then decide twice in the same process. */
async function job(source: string, base: string, head: string, incremental: boolean) {
  const directory = await mkdtemp(join(tmpdir(), "offing-bench-job-"));
  try {
    const started = performance.now();
    execFileSync("git", ["clone", "-q", "--depth", "1", pathToFileURL(source).href, directory], { stdio: "pipe" });
    const checkoutMs = performance.now() - started;
    const cold = await decide(directory, base, head, incremental);
    const jobMs = performance.now() - started;
    const warm = await decide(directory, base, head, incremental);
    return {
      cold: { checkoutMs, scanMs: cold.scanMs, jobMs },
      warm: { checkoutMs, scanMs: warm.scanMs, jobMs: checkoutMs + warm.scanMs },
      bytes: await objectBytes(directory),
      decision: cold.decision,
    };
  } finally {
    await rm(directory, { recursive: true, force: true });
  }
}

function p95(samples: Sample[]): Sample {
  const rank = (field: keyof Sample) => {
    const values = samples.map((sample) => sample[field]).sort((a, b) => a - b);
    return Math.round(values[Math.ceil(values.length * 0.95) - 1] ?? 0);
  };
  return { checkoutMs: rank("checkoutMs"), scanMs: rank("scanMs"), jobMs: rank("jobMs") };
}

async function evaluation(source: string, base: string, head: string, incremental: boolean, repetitions: number) {
  const jobs = [];
  for (let index = 0; index < repetitions; index++) {
    // A new process per job, so the cold run pays for module and data loading.
    const output = execFileSync(process.execPath, [script, "--job", source, base, head, String(incremental)], {
      encoding: "utf8",
      maxBuffer: 16 * 1024 * 1024,
    });
    jobs.push(JSON.parse(output) as Awaited<ReturnType<typeof job>>);
  }
  const [first] = jobs;
  if (!first) throw new Error("Repetitions must be at least 1.");
  return {
    cold: p95(jobs.map(({ cold }) => cold)),
    warm: p95(jobs.map(({ warm }) => warm)),
    bytes: first.bytes,
    decision: first.decision,
  };
}

export async function measureFixture(name: string, { sources, workflows, repetitions }: Size) {
  const source = await mkdtemp(join(tmpdir(), "offing-bench-source-"));
  try {
    git(source, "init", "-q", "-b", "main");
    git(source, "config", "uploadpack.allowAnySHA1InWant", "true");
    const base = await commit(source, baseFiles(sources, workflows));
    const head = await commit(source, changes[name] ?? {});
    const full = await evaluation(source, base, head, false, repetitions);
    const incremental = await evaluation(source, base, head, true, repetitions);
    const compared = ({ status, exitCode, reason, findings }: typeof full.decision) => ({
      status,
      exitCode,
      reason,
      introduced: findings.introduced,
      resolved: findings.resolved,
    });
    const misses = [
      ...(incremental.warm.scanMs < targets.warmMs ? [] : ["warm"]),
      ...(incremental.cold.jobMs < targets.coldMs ? [] : ["cold"]),
    ];
    return {
      fixture: name,
      mode: incremental.decision.incremental?.mode,
      reasons: incremental.decision.incremental?.reasons,
      status: full.decision.status,
      parity: isDeepStrictEqual(compared(full.decision), compared(incremental.decision)),
      checkout: { transferredBytes: full.bytes },
      full: { cold: full.cold, warm: full.warm },
      incremental: { cold: incremental.cold, warm: incremental.warm },
      misses,
    };
  } finally {
    await rm(source, { recursive: true, force: true });
  }
}

async function main() {
  const { values, positionals } = parseArgs({
    options: {
      job: { type: "boolean" },
      sources: { type: "string", default: "2000" },
      workflows: { type: "string", default: "50" },
      repetitions: { type: "string", default: "10" },
    },
    allowPositionals: true,
  });
  if (values.job) {
    const [source = "", base = "", head = "", incremental = ""] = positionals;
    process.stdout.write(JSON.stringify(await job(source, base, head, incremental === "true")));
    return;
  }
  const size = {
    sources: Number(values.sources),
    workflows: Number(values.workflows),
    repetitions: Number(values.repetitions),
  };
  const fixtures = [];
  for (const name of Object.keys(changes)) fixtures.push(await measureFixture(name, size));
  const runner = { platform: process.platform, arch: process.arch, node: process.version, cpus: cpus().length };
  process.stdout.write(JSON.stringify({ runner, ...size, percentile: 95, targets, fixtures }, null, 2) + "\n");
}

if (process.argv[1] === script) await main();
