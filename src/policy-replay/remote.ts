import { execFile } from "node:child_process";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { promisify } from "node:util";

import { DiffError } from "../diff.js";
import type { ReplaySample, ReplaySelection } from "./contracts.js";
import { remoteHistory } from "./history.js";

const execute = promisify(execFile);
const gitId = /^(?:[0-9a-f]{40}|[0-9a-f]{64})$/;

type RemoteSelection = Extract<ReplaySelection, { kind: "remote" }>;
interface ProviderSample {
  number: number;
  mergedAt: number;
  base?: string;
  head?: string;
}
interface RemoteCheckout {
  root: string;
  samples: ReplaySample[];
  close(): Promise<void>;
}

export function remoteSelection(input: string, last: number): RemoteSelection {
  const match = /^(github|gitlab):([a-z0-9_.-]+(?:\/[a-z0-9_.-]+)+)$/i.exec(input);
  const provider = match?.[1]?.toLowerCase();
  const repository = match?.[2];
  if (
    !repository ||
    (provider !== "github" && provider !== "gitlab") ||
    repository.split("/").some((part) => part === "." || part === ".." || part.startsWith("-")) ||
    (provider === "github" && repository.split("/").length !== 2)
  ) {
    throw new DiffError("--remote needs github:owner/repository or gitlab:group/project.");
  }
  return { kind: "remote", provider, repository, last };
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return value !== null && typeof value === "object" && !Array.isArray(value);
}

function object(value: unknown): Record<string, unknown> {
  if (!isRecord(value)) throw new DiffError("Invalid provider response.");
  return value;
}

function verifiedRef(value: unknown): string | undefined {
  return typeof value === "string" && gitId.test(value) ? value : undefined;
}

function providerRow(value: unknown, github: boolean): ProviderSample {
  const entry = object(value);
  const number = github ? entry.number : entry.iid;
  const merged = github ? entry.mergedAt : entry.merged_at;
  const mergedAt = typeof merged === "string" ? Date.parse(merged) : NaN;
  if (typeof number !== "number" || !Number.isSafeInteger(number) || number < 1 || !Number.isFinite(mergedAt)) {
    throw new DiffError("Provider returned invalid replay sample metadata.");
  }
  const refs = github || !entry.diff_refs ? {} : object(entry.diff_refs);
  const base = verifiedRef(github ? entry.baseRefOid : refs.base_sha);
  const head = verifiedRef(github ? entry.headRefOid : refs.head_sha);
  return { number, mergedAt, ...(base ? { base } : {}), ...(head ? { head } : {}) };
}

async function listSamples(root: string, selection: RemoteSelection, signal: AbortSignal): Promise<ProviderSample[]> {
  const { repository, last } = selection;
  const github = selection.provider === "github";
  const args = github
    ? [
        "pr",
        "list",
        "--repo",
        `github.com/${repository}`,
        "--state",
        "merged",
        "--search",
        "sort:merged-desc",
        "--limit",
        String(last),
        "--json",
        "number,mergedAt,baseRefOid,headRefOid",
      ]
    : [
        "api",
        "--hostname",
        "gitlab.com",
        `projects/${encodeURIComponent(repository)}/merge_requests?state=merged&order_by=merged_at&sort=desc&per_page=${last}`,
      ];
  const { stdout } = await execute(github ? "gh" : "glab", args, { cwd: root, signal, maxBuffer: 8 * 1024 * 1024 });
  const result: unknown = JSON.parse(stdout);
  if (!Array.isArray(result)) throw new DiffError("Provider returned an invalid replay sample list.");
  const rows = result.map((item: unknown) => providerRow(item, github));
  if (github) return rows;
  const detailed: ProviderSample[] = [];
  for (const row of rows) detailed.push(await gitlabRevisions(root, repository, row, signal));
  return detailed;
}

async function gitlabRevisions(root: string, repository: string, row: ProviderSample, signal: AbortSignal) {
  if (row.base && row.head) return row;
  try {
    const { stdout } = await execute(
      "glab",
      ["api", "--hostname", "gitlab.com", `projects/${encodeURIComponent(repository)}/merge_requests/${row.number}`],
      { cwd: root, signal, maxBuffer: 1024 * 1024 },
    );
    const details: unknown = JSON.parse(stdout);
    return providerRow(details, false);
  } catch {
    signal.throwIfAborted();
    return row;
  }
}

function acquireGit(root: string, signal: AbortSignal, args: string[]) {
  return execute("git", args, {
    cwd: root,
    signal,
    env: { ...process.env, GIT_TERMINAL_PROMPT: "0", GIT_NO_LAZY_FETCH: "1" },
  });
}

async function fetchObject(root: string, url: string, sha: string | undefined, signal: AbortSignal) {
  if (sha === undefined) return undefined;
  try {
    await acquireGit(root, signal, [
      "-c",
      "protocol.allow=never",
      "-c",
      "protocol.https.allow=always",
      "fetch",
      "--no-tags",
      "--no-recurse-submodules",
      "--depth=1",
      "--",
      url,
      sha,
    ]);
    return sha;
  } catch {
    signal.throwIfAborted();
    return undefined;
  }
}

export async function acquireRemoteHistory(selection: RemoteSelection): Promise<RemoteCheckout> {
  const root = await mkdtemp(join(tmpdir(), "offing-replay-remote-"));
  const close = () => rm(root, { force: true, recursive: true });
  const signal = AbortSignal.timeout(60_000);
  const url = `https://${selection.provider}.com/${selection.repository}.git`;
  try {
    await acquireGit(root, signal, ["init", "--bare", "--template="]);
    const samples = await remoteHistory(selection, async () => {
      const rows = await listSamples(root, selection, signal);
      const results: ProviderSample[] = [];
      const acquired = new Map<string, string | undefined>();
      const get = async (sha: string | undefined) => {
        if (sha === undefined) return undefined;
        if (!acquired.has(sha)) acquired.set(sha, await fetchObject(root, url, sha, signal));
        return acquired.get(sha);
      };
      for (const { number, mergedAt, base, head } of rows.slice(0, selection.last)) {
        const first = await get(base);
        const second = await get(head);
        results.push({ number, mergedAt, ...(first ? { base: first } : {}), ...(second ? { head: second } : {}) });
      }
      return results;
    });
    return { root, samples, close };
  } catch (error) {
    await close();
    throw new DiffError(`Cannot acquire remote history: ${error instanceof Error ? error.message : String(error)}`);
  }
}
