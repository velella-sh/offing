import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";

const errorObject = (error) => ({
  name: typeof error?.name === "string" ? error.name : "Error",
  message: typeof error?.message === "string" ? error.message : String(error),
  ...(typeof error?.code === "string" ? { code: error.code } : {}),
});

async function capture(fn) {
  try {
    return { ok: true, value: await fn() };
  } catch (error) {
    return { ok: false, error: errorObject(error) };
  }
}

const findingOf = (row) => ({
  id: row.id,
  ruleId: row.ruleId ?? "rule",
  detector: row.detector ?? "d",
  title: row.title ?? row.id,
  summary: row.summary ?? "s",
  severity: row.severity,
  confidence: "exact",
  location: row.location ?? { path: "package.json" },
  sources: [],
  ...(row.deadline === undefined ? {} : { deadline: row.deadline }),
  ...(row.replacement === undefined ? {} : { replacement: row.replacement }),
});

function responseFor(spec) {
  const status = spec.status ?? 200;
  const headers = { ...(spec.headers ?? {}) };
  if (spec.body !== undefined && typeof spec.body !== "string" && !headers["content-type"]) {
    headers["content-type"] = "application/json";
  }
  const payload = spec.repeat === undefined ? spec.body : "x".repeat(spec.repeat);
  const body = payload === undefined ? null : typeof payload === "string" ? payload : JSON.stringify(payload);
  return new Response(body, { status, headers });
}

export async function run(input, importOriginal) {
  switch (input.op) {
    case "treemap": {
      const { layoutTreemap } = await importOriginal("treemap.js");
      return layoutTreemap(input.findings, input.options ?? {});
    }
    case "treemapSvg": {
      const { renderTreemapSvg } = await importOriginal("treemap.js");
      return renderTreemapSvg(input.findings, input.options ?? {});
    }
    case "treemapId": {
      const { treemapFileId } = await importOriginal("treemap.js");
      return treemapFileId(input.path);
    }
    case "treemapConstants": {
      const treemap = await importOriginal("treemap.js");
      return {
        weight: treemap.TREEMAP_SEVERITY_WEIGHT,
        limit: treemap.TREEMAP_DIRECTORY_FILE_LIMIT,
        width: treemap.TREEMAP_DEFAULT_WIDTH,
        height: treemap.TREEMAP_DEFAULT_HEIGHT,
        palette: treemap.TREEMAP_PALETTE,
      };
    }
    case "watchSummarize": {
      const { summarizeFindings } = await importOriginal("watch.js");
      return summarizeFindings(input.findings.map(findingOf));
    }
    case "watchRender": {
      const { renderWatchText } = await importOriginal("watch.js");
      return renderWatchText(input.digest);
    }
    case "watchStateFile": {
      const { watchStateFile } = await importOriginal("watch.js");
      return watchStateFile({ HOME: input.home ?? "/home/test", XDG_CONFIG_HOME: input.xdg });
    }
    case "watchBoardTrend": {
      const { trendAgainst } = await importOriginal("watch-board.js");
      return trendAgainst(input.current, input.previous);
    }
    case "watchBoardCompare": {
      const { compareBoardSummaries } = await importOriginal("watch-board.js");
      const value = compareBoardSummaries(input.left, input.right);
      return value < 0 ? -1 : value > 0 ? 1 : 0;
    }
    case "watchBoardBars": {
      const { severityBars } = await importOriginal("watch-board.js");
      return severityBars(input.bySeverity, input.options ?? {});
    }
    case "watchBoardRank": {
      const { rankWatchBoard } = await importOriginal("watch-board.js");
      return rankWatchBoard(input.scanned, input.previous ?? {});
    }
    case "watchBoardRender": {
      const { renderWatchBoardText } = await importOriginal("watch-board.js");
      return renderWatchBoardText(input.board, input.options ?? {});
    }
    case "trackingRender": {
      const { renderTrackingIssue } = await importOriginal("action-tracking-issue.js");
      return renderTrackingIssue(input.findings.map(findingOf), input.previous, input.options);
    }
    case "trackingSnapshot": {
      const { readTrackingSnapshot } = await importOriginal("action-tracking-issue.js");
      return input.body === undefined ? undefined : readTrackingSnapshot(input.body);
    }
    case "trackingEventAllowed": {
      const { trackingIssueEventAllowed } = await importOriginal("action-tracking-issue.js");
      return trackingIssueEventAllowed(input.event);
    }
    case "trackingConstants": {
      const mod = await importOriginal("action-tracking-issue.js");
      return {
        marker: mod.TRACKING_ISSUE_MARKER,
        title: mod.TRACKING_ISSUE_TITLE,
        limit: mod.TRACKING_ISSUE_BODY_LIMIT,
      };
    }
    case "policyCacheKey": {
      const { replayScanKey } = await importOriginal("policy-replay/cache.js");
      return replayScanKey(input.revisions, input.provenance);
    }
    case "policyRemoteSelection": {
      const { remoteSelection } = await importOriginal("policy-replay/remote.js");
      const result = remoteSelection(input.input, input.last);
      return { ...result, kind: "remote" };
    }
    case "policyRemoteHistory": {
      const { remoteHistory } = await importOriginal("policy-replay/history.js");
      return remoteHistory(input.selection, async () => input.changes);
    }
    case "policyReport": {
      const { makeReplayReport } = await importOriginal("policy-replay/report.js");
      return makeReplayReport(input.provenance, input.policies, input.run);
    }
    case "policyMarkdown": {
      const { renderReplayMarkdown } = await importOriginal("policy-replay/report.js");
      return renderReplayMarkdown(input.report);
    }
    case "policyCompare": {
      const { compareSavedReplay } = await importOriginal("policy-replay/report.js");
      const directory = await mkdtemp(join(tmpdir(), "offing-campaign-recording-"));
      try {
        const path = join(directory, "saved.json");
        await writeFile(path, input.saved, "utf8");
        return await compareSavedReplay(input.current, path);
      } finally {
        await rm(directory, { recursive: true, force: true });
      }
    }
    case "policyRun": {
      const { runReplay } = await importOriginal("policy-replay/run.js");
      const store = new Map(Object.entries(input.cache ?? {}));
      const cache = {
        get: (key) => store.get(key),
        set: (key, value) => {
          store.set(key, value);
        },
      };
      const scanCalls = [];
      const result = await runReplay(input.samples, {
        provenance: input.provenance,
        policies: input.policies,
        budgetMs: input.budgetMs ?? 10_000,
        concurrency: input.concurrency ?? 2,
        cache,
        async scan(revisions, provenance, signal) {
          scanCalls.push([revisions.base, revisions.head]);
          const key = `${revisions.base}..${revisions.head}`;
          if (input.scans[key] === "throw") throw new Error("scan failed");
          if (input.scans[key] === "wait") {
            await new Promise((resolve) => {
              if (signal.aborted) return resolve();
              const fallback = setTimeout(resolve, 250);
              signal.addEventListener(
                "abort",
                () => {
                  clearTimeout(fallback);
                  resolve();
                },
                { once: true },
              );
            });
            return { kind: "scanned", value: { waited: key } };
          }
          return input.scans[key] ?? { kind: "no-data", reason: "missing" };
        },
        evaluate(scan, policy, provenance, revisions) {
          if (input.evaluateThrows?.[policy.id]) throw new Error("evaluate failed");
          return { policy: policy.id, value: scan?.score ?? 0, head: revisions.head };
        },
      });
      return {
        outcomes: result.outcomes,
        stopReason: result.stopReason,
        timing: { scanned: result.timing.scanned, cacheHits: result.timing.cacheHits },
        scanCalls: [...scanCalls].sort((a, b) => JSON.stringify(a).localeCompare(JSON.stringify(b))),
        cacheSize: store.size,
      };
    }
    case "budget": {
      const { createBudget } = await importOriginal("autopilot/limits/budget.js");
      let clock = input.start ?? 1000;
      const now = () => clock;
      const budget = createBudget(input.budget, now, input.started ?? 1000, input.used);
      const steps = [];
      for (const step of input.steps) {
        if (step.at !== undefined) clock = step.at;
        if (step.op === "begin") {
          const admission = budget.begin();
          if ("stop" in admission) {
            steps.push({ op: "begin", stop: admission.stop });
            continue;
          }
          const entry = { op: "begin", limits: admission.limits, checks: [], finishes: [] };
          for (const check of step.checks ?? []) {
            entry.checks.push(admission.check(check));
          }
          for (const finish of step.finishes ?? []) {
            entry.finishes.push(admission.finish(finish));
          }
          steps.push(entry);
        } else if (step.op === "clock") {
          clock = step.at;
        }
      }
      return { steps };
    }
    case "hostTokenNames": {
      const { campaignTokenNames } = await importOriginal("campaign/host-config.js");
      return campaignTokenNames(input.env);
    }
    case "hostCredential": {
      const { campaignCredential } = await importOriginal("campaign/host-config.js");
      return campaignCredential(input.env, input.name);
    }
    case "hostPermissions": {
      const { readHostPermissions } = await importOriginal("campaign/host-config.js");
      const directory = await mkdtemp(join(tmpdir(), "offing-campaign-recording-"));
      try {
        const file = join(directory, "permissions.json");
        if (input.raw !== undefined) await writeFile(file, input.raw, "utf8");
        else if (input.value !== undefined) await writeFile(file, JSON.stringify(input.value), "utf8");
        return await readHostPermissions(file);
      } finally {
        await rm(directory, { recursive: true, force: true });
      }
    }
    case "operationsPermission": {
      const { readOperationsPermission } = await importOriginal("campaign/host-config.js");
      const directory = await mkdtemp(join(tmpdir(), "offing-campaign-recording-"));
      try {
        const file = join(directory, "operations.json");
        if (input.raw !== undefined) await writeFile(file, input.raw, "utf8");
        else if (input.value !== undefined) await writeFile(file, JSON.stringify(input.value), "utf8");
        return await readOperationsPermission(file);
      } finally {
        await rm(directory, { recursive: true, force: true });
      }
    }
    case "approvedTargets": {
      const { approvedTargets } = await importOriginal("campaign/host-config.js");
      const targets = approvedTargets(input.state, input.permissions, input.env);
      return Object.fromEntries(
        [...targets].map(([row, target]) => [
          `${row.host}/${row.name}`,
          {
            repo: target.repo,
            baseBranch: target.baseBranch,
            gitlab: target.gitlab,
            origin: target.origin.href,
            token: target.token,
            actorId: target.actorId,
          },
        ]),
      );
    }
    case "campaignHttp": {
      const { campaignHttp } = await importOriginal("campaign/host-http.js");
      const calls = [];
      const waits = [];
      let nowValue = input.now ?? 1_000_000;
      let index = 0;
      const script = input.responses ?? [];
      const request = async (url, init) => {
        calls.push({ url: String(url), method: init.method, headers: init.headers, body: init.body ?? null, redirect: init.redirect });
        const spec = script[index++] ?? { status: 500, body: { message: "no script" } };
        if (spec.networkError) throw new TypeError("network down");
        return responseFor(spec);
      };
      const wait = async (ms) => {
        waits.push(ms);
      };
      const http = campaignHttp(new URL(input.base), input.authorization, { request, wait, now: () => nowValue });
      const results = [];
      for (const call of input.calls) {
        const outcome = await capture(() => http(call.endpoint, call.options));
        results.push({ ok: outcome.ok, ...(outcome.ok ? { value: outcome.value ?? null } : { error: outcome.error }) });
      }
      return { results, calls, waits };
    }
    case "forge": {
      const { openForge } = await importOriginal("campaign/forge.js");
      const target = {
        repo: input.target.repo,
        baseBranch: input.target.baseBranch,
        gitlab: input.target.gitlab,
        origin: new URL(input.target.origin),
        token: input.target.token,
        actorId: input.target.actorId,
      };
      const calls = [];
      let index = 0;
      const request = async (url, init) => {
        calls.push({
          url: String(url),
          method: init.method,
          body: init.body === undefined ? null : JSON.parse(String(init.body)),
          headers: init.headers,
        });
        const spec = input.responses[index++] ?? { status: 500, body: { message: "no script" } };
        if (spec.networkError) throw new TypeError("network down");
        return responseFor(spec);
      };
      const forge = await openForge(target, { request, wait: async () => {}, now: () => 1_000_000 });
      const results = [];
      for (const action of input.actions ?? []) {
        const outcome = await capture(async () => {
          if (action.call === "branch") return (await forge.branch(action.name)) ?? null;
          if (action.call === "find") return (await forge.find(action.branch)) ?? null;
          if (action.call === "create") return forge.create(action.expected, action.title, action.body);
          if (action.call === "request") return forge.request(action.number, action.expected);
          if (action.call === "close") return forge.close(action.number);
          if (action.call === "signals") return forge.signals(action.number, action.head, action.found);
          throw new Error("unknown forge action");
        });
        results.push({
          ok: outcome.ok,
          ...(outcome.ok ? { value: outcome.value ?? null } : { error: outcome.error }),
        });
      }
      return { requests: forge.requests, results, calls };
    }
    case "campaignRun": {
      const mod = await importOriginal("campaign/run.js");
      if (input.action === "transition") {
        const state = structuredClone(input.state);
        const row = state.repositories[input.index ?? 0];
        mod.transition(row, input.status, () => input.clock);
        return state;
      }
      if (input.action === "gap") {
        return mod.gap(input.state, input.batch, input.now) ?? null;
      }
      if (input.action === "control") {
        const state = structuredClone(input.state);
        const outcome = await capture(() => {
          mod.controlCampaign(state, input.control, input.repository, () => input.clock);
        });
        return { ok: outcome.ok, ...(outcome.ok ? {} : { error: outcome.error }), state };
      }
      if (input.action === "run") {
        const state = structuredClone(input.state);
        let now = input.clock ?? 0;
        let saves = 0;
        const snapshots = [];
        const executed = [];
        let active = 0;
        let peak = 0;
        const execution = {
          async execute(row, checkpoint) {
            active += 1;
            peak = Math.max(peak, active);
            executed.push(row.name);
            if (input.checkpoint) await checkpoint(input.checkpoint);
            active -= 1;
            return (input.outcomes ?? {})[row.name] ?? { status: "verified" };
          },
        };
        const outcome = await capture(() =>
          mod.runCampaign(
            state,
            execution,
            async () => {
              saves += 1;
              if (input.captureSnapshots) snapshots.push(JSON.stringify(state, null, 2) + "\n");
            },
            input.oneBatch ?? false,
            () => now,
          ),
        );
        return {
          ok: outcome.ok,
          ...(outcome.ok ? { result: outcome.value } : { error: outcome.error }),
          state,
          saves,
          ...(input.captureSnapshots ? { snapshots } : {}),
          executed: [...executed].sort(),
        };
      }
      throw new Error("unknown campaignRun action");
    }
    case "runInputs": {
      const { readRunInputs } = await importOriginal("campaign/run.js");
      const directory = await mkdtemp(join(tmpdir(), "offing-campaign-recording-"));
      try {
        const file = join(directory, "inputs.json");
        if (input.raw !== undefined) await writeFile(file, input.raw, "utf8");
        const map = await readRunInputs(file);
        return Object.fromEntries([...map].map(([key, value]) => [key, { ...value, checkout: "<dir>/" + value.checkout.split("/").at(-1), recording: "<dir>/" + value.recording.split("/").at(-1) }]));
      } finally {
        await rm(directory, { recursive: true, force: true });
      }
    }
    case "planUtilities": {
      const { latestFailures, testsPass, acceptsBaseline, replayLoopPrompt } = await importOriginal("autopilot/plan.js");
      if (input.action === "latestFailures") return latestFailures(input.runs);
      if (input.action === "testsPass") return testsPass(input.runs);
      if (input.action === "acceptsBaseline") return acceptsBaseline(input.runs, new Set(input.allowed));
      if (input.action === "replayLoopPrompt") {
        return replayLoopPrompt(input.packets, input.runs, input.files, (text) => text.replaceAll("SECRET", "***"));
      }
      throw new Error("unknown planUtilities action");
    }
    default:
      throw new TypeError(`unknown campaign recording op: ${input.op}`);
  }
}
