// Monthly count of outside public repositories that run Offing in CI. Method: docs/ADOPTION.md.
//
//   node dist/tools/ci-usage.js [--out file.json] [--date YYYY-MM-DD]
//
// Needs GITHUB_TOKEN or GH_TOKEN. Writes metrics/ci-usage/<YYYY-MM>.json, or nothing when a request fails.
import { mkdir, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { pathToFileURL } from "node:url";

import * as z from "zod/v4";

import { defaultFetch, type Fetcher } from "./adoption-metrics.js";

const API = "https://api.github.com/";
const OWN_ACCOUNTS = ["velella-sh", "arminazimi"];
export const QUERIES = ['"velella-sh/offing" path:.github/workflows', '"@velella/offing" path:.github/workflows'];
// GitHub code search ignores punctuation, so every hit is read and matched again.
const USES = /uses:\s*["']?velella-sh\/offing(\/[^@\s"']*)?@|@velella\/offing(?![\w-])/i;

export function runsOffing(workflow: string): boolean {
  return workflow.split("\n").some((line) => !line.trimStart().startsWith("#") && USES.test(line));
}

const searchPage = z.object({
  total_count: z.int(),
  incomplete_results: z.boolean(),
  items: z.array(z.object({ url: z.string(), repository: z.object({ full_name: z.string() }) })),
});

export async function countCiUsage(
  date: string,
  token: string,
  fetcher: Fetcher = defaultFetch,
  pause: (milliseconds: number) => Promise<unknown> = (milliseconds) =>
    new Promise((done) => setTimeout(done, milliseconds)),
) {
  const headers = { Authorization: `Bearer ${token}`, "X-GitHub-Api-Version": "2022-11-28" };
  const read = (url: string, accept: string) => fetcher(url, { ...headers, Accept: accept });
  const found = new Set<string>();
  let lowerBound = false;
  for (const query of QUERIES) {
    // Code search serves at most 1,000 results and allows about ten requests a minute.
    for (let page = 1; page <= 10; page++) {
      const url = `${API}search/code?q=${encodeURIComponent(query)}&per_page=100&page=${page}`;
      let response: Awaited<ReturnType<Fetcher>>;
      let attempts = 0;
      // The limit is shared with other workflow tokens, so a 429 can arrive even on the first request.
      do {
        // A retry waits out the whole one-minute window.
        await pause(attempts ? 65_000 : 7000);
        response = await read(url, "application/vnd.github+json");
      } while (response.status === 429 && ++attempts < 6);
      if (response.status !== 200)
        throw new Error(`GitHub code search returned HTTP ${response.status}: ${response.text.slice(0, 300)}`);
      const body = searchPage.parse(JSON.parse(response.text));
      lowerBound ||= body.incomplete_results || body.total_count > 1000;
      for (const hit of body.items) {
        const name = hit.repository.full_name.toLowerCase();
        if (found.has(name) || OWN_ACCOUNTS.includes(name.split("/")[0]!) || !hit.url.startsWith(API)) continue;
        const file = await read(hit.url, "application/vnd.github.raw+json");
        if (file.status === 404) continue;
        if (file.status !== 200) throw new Error(`GitHub returned HTTP ${file.status} for a workflow in ${name}.`);
        if (runsOffing(file.text)) found.add(name);
      }
      if (page * 100 >= body.total_count) break;
    }
  }
  return {
    month: date.slice(0, 7),
    date,
    count: found.size,
    lowerBound,
    repositories: [...found].sort(),
    queries: QUERIES,
  };
}

function option(name: string): string | undefined {
  const index = process.argv.indexOf(name);
  return index >= 0 ? process.argv[index + 1] : undefined;
}

async function main(): Promise<void> {
  const date = option("--date") ?? new Date().toISOString().slice(0, 10);
  if (!/^\d{4}-\d{2}-\d{2}$/.test(date)) throw new Error("--date must be YYYY-MM-DD.");
  const token = process.env.GITHUB_TOKEN ?? process.env.GH_TOKEN;
  if (!token) throw new Error("GitHub code search needs GITHUB_TOKEN or GH_TOKEN.");
  const out = resolve(option("--out") ?? `metrics/ci-usage/${date.slice(0, 7)}.json`);
  const result = await countCiUsage(date, token);
  await mkdir(dirname(out), { recursive: true });
  await writeFile(out, `${JSON.stringify(result, null, 2)}\n`);
  process.stdout.write(`Wrote ${out}: ${result.count} outside repositories\n`);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main().catch((error: unknown) => {
    console.error(error instanceof Error ? error.message : error);
    process.exitCode = 1;
  });
}
