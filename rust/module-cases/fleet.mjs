import { mkdtemp, readFile, readdir, rm, writeFile, mkdir } from "node:fs/promises";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";

const n = (value) => (value === undefined ? null : value);
const errorObject = (error) => ({
  name: typeof error?.name === "string" ? error.name : "Error",
  message: typeof error?.message === "string" ? error.message : String(error),
  ...(typeof error?.code === "string" ? { code: error.code } : {}),
});
const mapObject = (map) => Object.fromEntries(map);

async function temporary(prefix) {
  return mkdtemp(join(tmpdir(), `offing-fleet-recording-${prefix}-`));
}

function fakeHost(input) {
  const host = {
    origin: input.origin ?? "https://github.com",
    listRepositories: async (namespace) => {
      if (input.listError) throw new Error(input.listError);
      return input.repositories ?? [];
    },
    readDefaultBranchHead: async (repository) => {
      const head = input.heads?.[repository.name];
      if (head === undefined) throw new Error("missing head");
      return head;
    },
    fetchFilesAtCommit: async (repository, commit, directory, selection) => {
      input.fetchCalls?.push({
        name: repository.name,
        commit,
        patterns: [...selection.patterns],
        includesPackage: selection.includes("package.json"),
      });
      const key = `${repository.name}@${commit}`;
      const files = input.files?.[key];
      if (files === undefined || files === "error") throw new Error("unavailable");
      let bytes = 0;
      for (const [path, content] of Object.entries(files)) {
        const full = join(directory, path);
        await mkdir(dirname(full), { recursive: true });
        await writeFile(full, content);
        bytes += Buffer.byteLength(content);
      }
      return bytes;
    },
  };
  if (input.hasResolver) {
    host.resolveWorkflowRef = async (repository, reference) => {
      const value = input.resolver?.[`${repository}@${reference}`];
      if (value === null || value === undefined) throw new Error("denied");
      return value;
    };
  }
  return host;
}

function normalizeWorkflow(workflow) {
  if (workflow === null) return null;
  return {
    standalone: workflow.standalone,
    callable: workflow.callable,
    defaults: mapObject(workflow.defaults),
    actions: workflow.actions.map((entry) => ({ uses: entry.uses, inputs: mapObject(entry.inputs) })),
    calls: workflow.calls.map((entry) => ({ uses: entry.uses, inputs: mapObject(entry.inputs) })),
  };
}

function parseTreeSources(sources) {
  return new Map(Object.entries(sources).map(([path, source]) => [path, source === null ? null : source]));
}

export async function run(input, importOriginal) {
  switch (input.op) {
    case "codeowners": {
      const { parseCodeowners, ownersOf, groupByOwner, renderOwnerGroupsText } = await importOriginal("codeowners.js");
      const rules = parseCodeowners(input.text, input.host ?? "github");
      const groups = groupByOwner({ root: "/repo", findings: input.findings }, rules, input.codeowners ?? null);
      return {
        owners: input.paths.map((path) => ownersOf(rules, path)),
        groups,
        text: renderOwnerGroupsText(groups),
      };
    }
    case "forecastBuild":
    case "forecastCompare":
    case "forecastText":
    case "forecastCard":
    case "forecastCalendars":
    case "forecastDigests":
    case "fallback": {
      const model = await importOriginal("fleet-forecast/model.js");
      const render = await importOriginal("fleet-forecast/render.js");
      if (input.op === "forecastBuild") return model.buildFleetForecast(input.repositories, input.today);
      if (input.op === "forecastCompare")
        return model.compareFleetForecast(input.previous, input.current, input.observations);
      if (input.op === "forecastText") return render.renderFleetForecastText(input.forecast, input.by);
      if (input.op === "forecastCard") return render.renderFleetForecastCard(input.forecast, input.theme);
      if (input.op === "forecastCalendars") return mapObject(render.renderFleetCalendars(input.forecast));
      if (input.op === "forecastDigests") return mapObject(render.renderFleetDigests(input.forecast));
      const capture = await importOriginal("fleet-forecast/capture.js");
      return capture.applyFallbackOwners(input.repositories, input.owners);
    }
    case "forecastRecording": {
      const mod = await importOriginal("fleet-forecast/input.js");
      try {
        return { ok: true, value: mod.parseForecastRecording(input.source) };
      } catch (error) {
        return { ok: false, error: errorObject(error) };
      }
    }
    case "ics": {
      const { renderForecastIcs, renderDeadlineCalendar } = await importOriginal("forecast-ics.js");
      if (input.kind === "calendar") return renderDeadlineCalendar(input.today, input.deadlines);
      return renderForecastIcs(input.forecast, input.findings ?? []);
    }
    case "shared": {
      const shared = await importOriginal("reporters/shared.js");
      switch (input.fn) {
        case "displayLocation":
          return shared.displayLocation(input.location);
        case "compare":
          return shared.compare(input.left, input.right);
        case "findingOrder":
          return shared.findingOrder(input.left, input.right);
        case "describeData":
          return shared.describeData(input.data);
        case "severityRank":
          return shared.severityRank(input.severity);
        case "escapeMarkdown":
          return shared.escapeMarkdown(input.value);
        default:
          throw new Error("unknown shared function");
      }
    }
    case "fleetMatches":
    case "fleetSkip":
    case "safeFindings":
    case "needsPinned": {
      const fleet = await importOriginal("fleet/index.js");
      if (input.op === "fleetMatches") return fleet.matches(input.name, input.patterns);
      if (input.op === "fleetSkip") return n(fleet.fleetSkipReason(input.repo, input.options, input.pinned));
      if (input.op === "safeFindings") return fleet.safeFindings(input.findings);
      return fleet.needsPinnedInputs(input.options);
    }
    case "fleetInputs": {
      const { fleetInputs } = await importOriginal("fleet/index.js");
      const host = fakeHost(input);
      const result = await fleetInputs(host, input.namespace, input.pins);
      return result.map(({ repo, pin }) => ({ repo, pin: pin ?? null }));
    }
    case "cacheKey": {
      const { fleetCacheKey } = await importOriginal("fleet/cache.js");
      return fleetCacheKey(input.parts);
    }
    case "rateLimit": {
      const { fleetRateLimitDelay } = await importOriginal("fleet/http.js");
      const response = new Response(null, { status: input.status, headers: input.headers ?? {} });
      return n(fleetRateLimitDelay(response, input.now));
    }
    case "remoteValidation": {
      const remote = await importOriginal("fleet/remote.js");
      if (input.fn === "validRepositoryPath") return remote.validRepositoryPath(input.value);
      if (input.fn === "validCommit") return remote.validCommit(input.value);
      if (input.fn === "gitlabBase") {
        try {
          const url = remote.gitlabBase(input.value);
          return { ok: true, value: { href: url.href, pathname: url.pathname, origin: url.origin, hostname: url.hostname } };
        } catch (error) {
          return { ok: false, error: errorObject(error) };
        }
      }
      if (input.fn === "githubToken") return n(await remote.githubFleetToken(input.env));
      throw new Error("unknown remote validation function");
    }
    case "remoteHost": {
      const remote = await importOriginal("fleet/remote.js");
      const requests = [];
      const routes = input.routes ?? {};
      const request = async (resource, options = {}) => {
        const url = resource instanceof Request ? resource.url : String(resource);
        const headers = new Headers(options.headers);
        requests.push({
          url,
          authorization: headers.get("authorization"),
          privateToken: headers.get("private-token"),
          accept: headers.get("accept"),
          redirect: options.redirect ?? null,
        });
        const route = routes[url];
        if (!route) return new Response("not routed", { status: 404 });
        const status = route.status ?? 200;
        if (options.redirect === "error" && [301, 302, 303, 307, 308].includes(status)) {
          throw new TypeError("fetch failed");
        }
        const responseHeaders = route.headers ?? {};
        if (route.body === null || route.body === undefined) {
          return new Response(null, { status, headers: responseHeaders });
        }
        const body = typeof route.body === "string" ? route.body : JSON.stringify(route.body);
        return new Response(body, { status, headers: responseHeaders });
      };
      try {
        const options = { request, wait: async () => undefined, ...(input.api ? { api: input.api } : {}), ...(input.origin ? { origin: input.origin } : {}) };
        const host = input.provider === "gitlab"
          ? remote.gitlabFleetHost(input.url, input.token, options)
          : remote.githubFleetHost(input.token, options);
        let result;
        if (input.action === "list") result = await host.listRepositories(input.namespace);
        else if (input.action === "readRepository") result = await host.readRepository(input.name);
        else if (input.action === "resolveWorkflowRef") result = await host.resolveWorkflowRef(input.name, input.ref);
        else if (input.action === "branchHead") result = await host.readDefaultBranchHead(input.repo);
        return { ok: true, value: n(result), requests };
      } catch (error) {
        return { ok: false, error: errorObject(error), requests };
      }
    }
    case "topologyParse": {
      const { parseRolloutWorkflow } = await importOriginal("fleet/rollout/topology.js");
      return normalizeWorkflow(parseRolloutWorkflow(input.source));
    }
    case "topologyResolve": {
      const { parseRolloutWorkflow, resolveTopology } = await importOriginal("fleet/rollout/topology.js");
      const tree = new Map(Object.entries(input.tree).map(([path, source]) => [path, parseRolloutWorkflow(source)]));
      const trees = input.reader.trees ?? {};
      const treeCache = new Map();
      const reader = {
        read: async (location) => {
          const key = `${location.repository}@${location.commit}`;
          if (!(key in trees)) return undefined;
          if (!treeCache.has(key)) {
            treeCache.set(key, new Map(Object.entries(trees[key]).map(([path, source]) => [path, parseRolloutWorkflow(source)])));
          }
          return treeCache.get(key);
        },
      };
      if (input.reader.hasResolver) {
        reader.resolveRef = async (repository, ref) => {
          const value = input.reader.refs?.[`${repository}@${ref}`];
          return value === null || value === undefined ? undefined : value;
        };
      }
      const topology = await resolveTopology(input.root, tree, reader, input.maxDepth);
      return { installations: topology.installations, issues: [...topology.issues].sort() };
    }
    case "rolloutPlan": {
      const { planRollout } = await importOriginal("fleet/rollout/plan.js");
      const propose = async (request) => {
        const entry = input.proposals?.[request.repository];
        if (entry === "throw") throw new Error("proposal failed");
        return structuredClone(entry);
      };
      try {
        return { ok: true, value: await planRollout(input.inventory, input.options, propose) };
      } catch (error) {
        return { ok: false, error: errorObject(error) };
      }
    }
    case "rolloutCheck": {
      const { checkWave } = await importOriginal("fleet/rollout/plan.js");
      const heads = new Map(Object.entries(input.heads));
      return checkWave(input.wave, heads, input.failures, { maxFailures: input.maxFailures });
    }
    case "rolloutInventory": {
      const { inventoryRollout } = await importOriginal("fleet/rollout/inventory.js");
      const fetchCalls = [];
      const host = fakeHost({ ...input, fetchCalls });
      try {
        const value = await inventoryRollout(host, input.namespace, input.options ?? {});
        fetchCalls.sort((a, b) => `${a.name}@${a.commit}`.localeCompare(`${b.name}@${b.commit}`));
        return { ok: true, value, fetchCalls };
      } catch (error) {
        fetchCalls.sort((a, b) => `${a.name}@${a.commit}`.localeCompare(`${b.name}@${b.commit}`));
        return { ok: false, error: errorObject(error), fetchCalls };
      }
    }
    case "campaignBoard": {
      const { campaignBoard } = await importOriginal("campaign-board/model.js");
      return campaignBoard(input.state);
    }
    case "campaignHelpers": {
      const { campaignBranch, publicationUrl } = await importOriginal("campaign/document.js");
      if (input.fn === "branch") return campaignBranch(input.id, input.row);
      return n(publicationUrl(input.row));
    }
    case "campaignDocument": {
      const { readCampaign, readCampaignState, readCampaignFleet } = await importOriginal("campaign/document.js");
      const directory = await temporary("campaign");
      try {
        const file = join(directory, input.kind === "campaign" ? "input.yml" : "input.json");
        if (!input.missing) await writeFile(file, input.text);
        if (input.kind === "campaign") return await readCampaign(file);
        if (input.kind === "state") return await readCampaignState(file);
        return await readCampaignFleet(file);
      } finally {
        await rm(directory, { recursive: true, force: true });
      }
    }
    case "autopilotState": {
      const { startRun, advanceRun } = await importOriginal("autopilot/state.js");
      try {
        const run = startRun(input.mode);
        for (const step of input.steps ?? []) advanceRun(run, step);
        return { ok: true, value: run };
      } catch (error) {
        return { ok: false, error: errorObject(error) };
      }
    }
    case "agentMakeResult": {
      const { makeResult } = await importOriginal("agent-drivers/contract.js");
      return makeResult(input.driver, input.output, input.filesTouched, input.usage, input.turns);
    }
    case "agentMetrics": {
      const { readMetrics } = await importOriginal("agent-drivers/usage.js");
      return readMetrics(input.name, input.stdout);
    }
    case "agentTruncate": {
      const { truncate } = await importOriginal("agent-drivers/process.js");
      return truncate(input.value);
    }
    case "agentProcess": {
      const { runProcess, runShell } = await importOriginal("agent-drivers/process.js");
      return input.shell
        ? runShell(input.command, input.options)
        : runProcess(input.executable, input.args ?? [], input.options);
    }
    case "agentCommand": {
      const { createCommandAgent } = await importOriginal("agent-drivers/command.js");
      const root = await temporary("command");
      const cwd = join(root, "checkout");
      await mkdir(cwd);
      await writeFile(join(cwd, "example.txt"), "before\n");
      const driver = resolve("docs/spec/agent-driver/example/driver.mjs");
      try {
        const agent = createCommandAgent({
          command: `node "${driver}"`,
          requireResult: input.requireResult === true,
        });
        const output = await agent.run({
          worktreePath: cwd,
          allowedPaths: input.allowedPaths,
          prompt: input.prompt,
          timeoutMs: input.timeoutMs,
        });
        return {
          output,
          file: await readFile(join(cwd, "example.txt"), "utf8"),
          entries: (await readdir(cwd)).sort(),
        };
      } finally {
        await rm(root, { recursive: true, force: true });
      }
    }
    case "forecastRepository": {
      const { buildRepositoryForecast } = await importOriginal("forecast.js");
      return buildRepositoryForecast(
        input.result,
        input.months,
        input.minimum === undefined ? undefined : input.minimum,
      );
    }
    case "receipt": {
      const { buildReceipt } = await importOriginal("receipt.js");
      return buildReceipt(input.before, input.after, input.options);
    }
    case "proofSummary": {
      const { checkSummary } = await importOriginal("proof/document.js");
      checkSummary(input.proof);
      return "ok";
    }
    case "proofLogs": {
      const { logEvidence } = await importOriginal("proof/document.js");
      return logEvidence(input.proof);
    }
    case "proofPublish": {
      const { prepareProofPublication } = await importOriginal("proof/publish.js");
      const logs = new Map(Object.entries(input.logs));
      const result = await prepareProofPublication(input.proof, logs, input.env, input.secretEnv);
      return { body: result.body, files: mapObject(result.files) };
    }
    case "policyReference": {
      const { parsePolicyReference } = await importOriginal("fleet-policy/reference.js");
      try {
        return { ok: true, value: n(parsePolicyReference(input.source)) };
      } catch (error) {
        return { ok: false, error: errorObject(error) };
      }
    }
    case "policyRemote": {
      const { parsePolicyReference } = await importOriginal("fleet-policy/reference.js");
      const { fetchRemotePolicy } = await importOriginal("fleet-policy/remote.js");
      const reference = parsePolicyReference(input.source);
      const requests = [];
      const hostCalls = [];
      const routes = input.routes ?? {};
      const request = async (resource, options = {}) => {
        const url = resource instanceof Request ? resource.url : String(resource);
        const headers = new Headers(options.headers);
        requests.push({
          url,
          authorization: headers.get("authorization"),
          privateToken: headers.get("private-token"),
          accept: headers.get("accept"),
          redirect: options.redirect ?? null,
        });
        const route = routes[url];
        if (!route) return new Response("not routed", { status: 404 });
        const status = route.status ?? 200;
        if (options.redirect === "error" && [301, 302, 303, 307, 308].includes(status)) {
          throw new TypeError("fetch failed");
        }
        if (route.body === null || route.body === undefined) return new Response(null, { status });
        const body = typeof route.body === "string" ? route.body : JSON.stringify(route.body);
        return new Response(body, { status, headers: route.headers ?? {} });
      };
      const host = {
        async fetchFilesAtCommit(repository, commit, directory, selection) {
          hostCalls.push({
            name: repository.name,
            commit,
            patterns: [...selection.patterns],
            includesPath: selection.includes(reference.path),
            excludesOther: !selection.includes("other.json"),
          });
          const content = input.hostFiles?.[reference.path];
          if (content === undefined) return 0;
          const full = join(directory, ...reference.path.split("/"));
          await mkdir(dirname(full), { recursive: true });
          await writeFile(full, content);
          return Buffer.byteLength(content);
        },
      };
      try {
        const value = await fetchRemotePolicy(reference, request, input.env ?? {}, input.useHost === false ? undefined : host);
        return { ok: true, value, requests, hostCalls };
      } catch (error) {
        return { ok: false, error: errorObject(error), requests, hostCalls };
      }
    }
    default:
      throw new Error(`unknown fleet recording op ${input.op}`);
  }
}
