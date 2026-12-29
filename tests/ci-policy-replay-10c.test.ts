import assert from "node:assert/strict";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

import { diskReplayCache, replayScanKey } from "../src/policy-replay/cache.js";
import type { ReplayPolicy, ReplayProvenance, ReplaySample } from "../src/policy-replay/contracts.js";
import type { ReplayRunOptions } from "../src/policy-replay/run.js";
import { runReplay } from "../src/policy-replay/run.js";

const head = "b".repeat(40);
const revisions = { base: "a".repeat(40), head };
const provenance: ReplayProvenance = {
  selection: { kind: "local", tip: head, last: 2 },
  evaluatedAt: "2026-12-28T00:00:00.000Z",
  engineVersion: "fixture",
  ebbDataVersion: "fixture-ebb",
  scanConfigDigest: "fixture-config",
};
const policies: ReplayPolicy[] = [
  { id: "observe", mode: "observe" },
  { id: "protect", mode: "protect", threshold: "high" },
];
const samples: ReplaySample[] = [
  { id: "sample-1", unit: { kind: "commit", head }, revisions, state: "ready" },
  { id: "sample-2", unit: { kind: "commit", head }, revisions, state: "ready" },
];

test("one scan for concurrent identical inputs; policy order is independent of scan cache", async (t) => {
  const root = await mkdtemp(join(tmpdir(), "offing-replay-cache-"));
  t.after(() => rm(root, { recursive: true, force: true }));
  const cache = () => diskReplayCache(root, (value): value is string => typeof value === "string");
  const scanned: string[] = [];
  const options: ReplayRunOptions<string, string> = {
    provenance,
    policies,
    budgetMs: 2000,
    concurrency: 2,
    cache: cache(),
    scan: async (revisions, pinned) => {
      scanned.push(replayScanKey(revisions, pinned));
      return { kind: "scanned", value: revisions.head };
    },
    evaluate: (scan, policy) => `${policy.id}:${scan}`,
  };
  const cold = await runReplay(samples, options);
  assert.equal(cold.timing.scanned, 1);
  assert.equal(scanned.length, 1);
  const warm = await runReplay(samples, { ...options, cache: cache(), policies: [...policies].reverse() });
  assert.equal(warm.timing.cacheHits, 2);
  assert.equal(warm.timing.medianMs, null);
  const decisions = (run: typeof cold) =>
    run.outcomes.flatMap((outcome) =>
      outcome.state === "evaluated" ? outcome.decisions.map(({ decision }) => decision).sort() : [],
    );
  assert.deepEqual(decisions(warm), decisions(cold));
  await runReplay(samples, { ...options, provenance: { ...provenance, ebbDataVersion: "changed" } });
  assert.equal(scanned.length, 2);
  await writeFile(join(root, "unrelated.json"), "{bad");
  assert.equal(cache().get("missing"), undefined);
});

test("incomplete replay preserves completed data and can resume", async () => {
  const data = new Map<string, string>();
  const cache = { get: (key: string) => data.get(key), set: (key: string, value: string) => data.set(key, value) };
  const next = { base: head, head: "c".repeat(40) };
  const inputs = [
    ...samples.slice(0, 1),
    { id: "next", unit: { kind: "commit", head: next.head }, revisions: next, state: "ready" },
  ] satisfies ReplaySample[];
  const options: ReplayRunOptions<string, string> = {
    provenance,
    policies,
    cache,
    budgetMs: 30,
    concurrency: 1,
    scan: async (pair, _snapshot, signal) => {
      if (pair.head === next.head) {
        await new Promise<void>((resolve) => {
          const timer = setTimeout(resolve, 300);
          signal.addEventListener(
            "abort",
            () => {
              clearTimeout(timer);
              resolve();
            },
            { once: true },
          );
        });
        signal.throwIfAborted();
      }
      return { kind: "scanned", value: pair.head };
    },
    evaluate: (scan) => scan,
  };
  const partial = await runReplay(inputs, options);
  assert.equal(partial.stopReason, "time-budget");
  assert.deepEqual(
    partial.outcomes.map(({ state }) => state),
    ["evaluated", "pending"],
  );
  const resumed = await runReplay(inputs, {
    ...options,
    budgetMs: 2000,
    scan: async (pair) => ({ kind: "scanned", value: pair.head }),
  });
  assert.equal(resumed.stopReason, "complete");
  assert.equal(resumed.timing.cacheHits, 1);
  assert.equal(resumed.timing.scanned, 1);
});
