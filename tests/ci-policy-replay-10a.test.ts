import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

import type {
  ReplayBenchmark,
  ReplayCounts,
  ReplayProposalEvidence,
  ReplaySample,
  ReplayTiming,
} from "../src/policy-replay/contracts.js";

interface Fixture {
  tip: string;
  firstParent: string[];
  qualifyingChange: string;
  expect: { evaluated: number; unknown: number; observeBlocked: number; protectBlocked: number };
  executions: Record<"cold" | "warm", Omit<ReplayTiming, "runner">>;
}

const fixture = JSON.parse(
  await readFile(new URL("../../tests/fixtures/ci-policy-replay-10a/acceptance.json", import.meta.url), "utf8"),
) as Fixture;

const samples: ReplaySample[] = fixture.firstParent.map((head, index) => {
  const base = fixture.firstParent[index + 1];
  const unit = { kind: "commit", head } as const;
  return base
    ? { id: head, unit, state: "ready", revisions: { base, head } }
    : { id: head, unit, state: "unknown", reason: "root-commit" };
});

test("acceptance fixture contains four comparable first-parent pairs and a root with no base", () => {
  assert.equal(samples[0]?.id, fixture.tip);
  assert.equal(new Set(samples.map((sample) => sample.id)).size, samples.length);
  for (const [index, sample] of samples.entries()) {
    if (sample.state !== "ready") continue;
    assert.deepEqual(sample.revisions, { base: samples[index + 1]?.id, head: sample.id });
  }
  assert.equal(samples.filter((sample) => sample.state === "ready").length, fixture.expect.evaluated);
  assert.equal(samples.filter((sample) => sample.state === "unknown").length, fixture.expect.unknown);
  assert.ok(samples.some((sample) => sample.id === fixture.qualifyingChange && sample.state === "ready"));
});

test("proposal evidence is optional and cold and warm fixtures share counts and provenance", () => {
  const counts: ReplayCounts = {
    evaluated: fixture.expect.evaluated,
    unknown: fixture.expect.unknown,
    excluded: 0,
    noData: 0,
    unsupported: 0,
    errors: 0,
    pending: 0,
    policies: [
      { policy: { id: "observe", mode: "observe" }, blocked: fixture.expect.observeBlocked },
      { policy: { id: "protect-high", mode: "protect", threshold: "high" }, blocked: fixture.expect.protectBlocked },
    ],
  };
  const cold: ReplayBenchmark = {
    provenance: {
      evaluatedAt: "2026-12-28T00:00:00Z",
      engineVersion: "fixture-engine",
      ebbDataVersion: "fixture-ebb",
      scanConfigDigest: "fixture-config",
      selection: { kind: "local", tip: fixture.tip, last: 5 },
    },
    counts,
    timing: { ...fixture.executions.cold, runner: { platform: "linux", arch: "arm64", node: "24" } },
    stopReason: "complete",
  };
  const warm = { ...cold, timing: { ...cold.timing, ...fixture.executions.warm } };
  const absent: ReplayProposalEvidence = {};
  const present: ReplayProposalEvidence = { replayBenchmark: warm };
  assert.deepEqual(Object.keys(absent), []);
  assert.deepEqual(present.replayBenchmark?.counts, cold.counts);
  assert.deepEqual(present.replayBenchmark?.provenance, cold.provenance);
  assert.equal(warm.timing.cacheHits, cold.timing.scanned);
  assert.equal(warm.timing.p95Ms, null);
});
