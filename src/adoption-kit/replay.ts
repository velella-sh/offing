import { z } from "zod/v4";
import type { AdoptionProvenance } from "./contracts.js";

const count = z.number().int().nonnegative();
const benchmark = z.object({
  provenance: z.looseObject({
    evaluatedAt: z.string(),
    engineVersion: z.string(),
    ebbDataVersion: z.string(),
    selection: z.object({ kind: z.literal("local"), tip: z.string(), last: count }),
  }),
  counts: z.object({
    evaluated: count,
    unknown: count,
    excluded: count,
    noData: count,
    unsupported: count,
    errors: count,
    pending: count,
    policies: z.array(
      z.object({
        policy: z.looseObject({
          id: z.string(),
          mode: z.enum(["observe", "protect", "enforce"]),
          threshold: z.string().optional(),
        }),
        blocked: count,
      }),
    ),
  }),
  timing: z.object({
    scanned: count,
    cacheHits: count,
    medianMs: z.number().nonnegative().nullable(),
    p95Ms: z.number().nonnegative().nullable(),
    runner: z.object({ platform: z.string(), arch: z.string(), node: z.string() }),
  }),
  stopReason: z.enum(["complete", "time-budget"]),
});
const replay = z.object({
  schemaVersion: z.literal("offing.policy-replay.v1"),
  replayBenchmark: benchmark,
});

export function attachReplay(value: unknown, provenance: AdoptionProvenance) {
  const { replayBenchmark } = replay.parse(value);
  const supplied = replayBenchmark.provenance;
  if (
    supplied.selection.tip !== provenance.base ||
    supplied.ebbDataVersion !== provenance.ebbDataVersion ||
    supplied.engineVersion !== provenance.engineVersion
  ) {
    throw new Error("Replay evidence must use the proposal base, Offing version and Ebb version.");
  }
  return replayBenchmark;
}
