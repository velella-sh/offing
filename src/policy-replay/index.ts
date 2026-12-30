import { createHash } from "node:crypto";
import { join } from "node:path";
import { evaluateCiDecision } from "../ci-gate/evaluate.js";
import { defaultCacheDirectory } from "../cache-paths.js";
import { readBaselines } from "../baseline.js";
import type { OffingConfig } from "../config.js";
import { getActiveData } from "../ebb-data.js";
import { resolveLifecyclePolicy } from "../fleet-policy/load.js";
import type { Detector } from "../sdk.js";
import { VERSION } from "../version.js";
import { diskReplayCache } from "./cache.js";
import type { ReplayPolicy } from "./contracts.js";
import { localHistory } from "./history.js";
import { acquireRemoteHistory, remoteSelection } from "./remote.js";
import { makeReplayReport } from "./report.js";
import { runReplay } from "./run.js";
import { isReplayEvidence, scanChange } from "./scan.js";

interface ReplayOptions {
  root: string;
  last: number;
  budgetMs: number;
  concurrency: number;
  detectors: readonly Detector[];
  policies: readonly ReplayPolicy[];
  config: OffingConfig | undefined;
  remote: string | undefined;
}

function digest(value: unknown): string {
  return createHash("sha256")
    .update(JSON.stringify(value ?? null))
    .digest("hex");
}

async function pinReplayInputs({ root, config }: ReplayOptions, today: string) {
  const [active, policy, baseline] = await Promise.all([
    getActiveData(),
    resolveLifecyclePolicy({ root, today, config }),
    config?.baseline?.length ? readBaselines(config.baseline) : undefined,
  ]);
  const settings = {
    kubeVersion: process.env.OFFING_KUBE_VERSION || config?.kubeVersion,
    selfHostedLabels: config?.selfHostedLabels,
    support: config?.support,
  };
  return {
    settings,
    gate: { config, policy, baseline, today },
    provenance: {
      evaluatedAt: `${today}T00:00:00.000Z`,
      engineVersion: VERSION,
      ebbDataVersion: active.info.version,
      scanConfigDigest: digest([config?.ignore, settings]),
      baselineDigest: digest(baseline),
      policyDigest: digest([config?.failOn, policy]),
    },
  };
}

export async function replay(options: ReplayOptions) {
  const { root, last, config } = options;
  const today = new Date().toISOString().slice(0, 10);
  const pinned = await pinReplayInputs(options, today);
  const remote = options.remote ? remoteSelection(options.remote, last) : undefined;
  const checkout = remote ? await acquireRemoteHistory(remote) : undefined;
  try {
    const history =
      remote && checkout ? { selection: remote, samples: checkout.samples } : localHistory(root, "HEAD", last);
    const provenance = {
      selection: history.selection,
      ...pinned.provenance,
    };
    const run = await runReplay(history.samples, {
      provenance,
      policies: options.policies,
      budgetMs: options.budgetMs,
      concurrency: options.concurrency,
      cache: diskReplayCache(join(defaultCacheDirectory(), "policy-replay"), isReplayEvidence),
      scan: scanChange({
        historyRoot: checkout?.root ?? root,
        repositorySettings: pinned.settings,
        detectors: options.detectors,
        gate: pinned.gate,
      }),
      evaluate: (scan, policy, { evaluatedAt, engineVersion, ebbDataVersion }, scope) =>
        evaluateCiDecision(scan, policy, config?.failOn ?? "high", {
          scope,
          provenance: { evaluatedAt, engineVersion, ebbDataVersion },
        }),
    });
    return makeReplayReport(provenance, options.policies, run);
  } finally {
    await checkout?.close();
  }
}
