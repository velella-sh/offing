import { mkdtempSync, mkdirSync, rmSync, writeFileSync, readFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";

async function withTempFiles(files, run) {
  const root = mkdtempSync(path.join(tmpdir(), 'offing-workflow-'));
  try {
    for (const [name, contents] of Object.entries(files ?? {})) {
      const target = path.join(root, name);
      mkdirSync(path.dirname(target), { recursive: true });
      writeFileSync(target, typeof contents === 'string' ? contents : Buffer.from(contents.base64, 'base64'));
    }
    return await run(root);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function mockRegistryTransport(responses) {
  return async (url, init = {}) => {
    const target = new URL(String(url));
    const method = (init.method ?? "GET").toUpperCase();
    const entry = (responses ?? []).find((candidate) => {
      if (candidate.method && candidate.method.toUpperCase() !== method) return false;
      if (candidate.path && candidate.path !== target.pathname) return false;
      if (candidate.origin && candidate.origin !== target.origin) return false;
      if (candidate.period === "first" && target.searchParams.get("page") !== "1") return false;
      if (candidate.period === "later" && target.searchParams.get("page") === "1") return false;
      if (candidate.query) {
        for (const [key, value] of Object.entries(candidate.query)) {
          if (target.searchParams.get(key) !== value) return false;
        }
      }
      return true;
    });
    if (!entry) return new Response("{}", { status: 404 });
    const status = entry.status ?? 200;
    if (entry.json !== undefined) {
      return Response.json(entry.json, { status, headers: entry.headers ?? {} });
    }
    return new Response(entry.body ?? null, { status, headers: entry.headers ?? {} });
  };
}

function fakeGitHub(actions, fail = false) {
  return async (url) => {
    if (fail) return new Response("{}", { status: 403 });
    const target = new URL(String(url));
    const parts = target.pathname.split("/");
    const [, , owner, repo, kind, ...rest] = parts;
    const text = actions?.[`${owner}/${repo}`];
    if (text !== undefined && kind === "commits") {
      const ref = rest[0] ?? "";
      const sha = /^[a-f0-9]{40}$/i.test(ref) ? ref.toLowerCase() : "a".repeat(40);
      return Response.json({ sha });
    }
    if (text !== undefined && kind === "contents" && rest.at(-1) === "action.yml") {
      return Response.json({ content: Buffer.from(text).toString("base64") });
    }
    if (text !== undefined && kind === "contents" && rest.at(-1) === "action.yaml") {
      return Response.json({ content: Buffer.from(text).toString("base64") });
    }
    return new Response("{}", { status: 404 });
  };
}

function normalizeFinding(finding) {
  const value = { ...finding };
  if (value.dependencyPath === undefined) delete value.dependencyPath;
  if (value.location) {
    const location = { ...value.location };
    if (location.line === undefined) delete location.line;
    value.location = location;
  }
  return value;
}

function normalizeRootError(error, root) {
  if (error && typeof error === "object" && typeof error.message === "string") {
    const normalized = new Error(error.message.split(root).join("<root>").replaceAll("\\", "/"));
    if (typeof error.name === "string") normalized.name = error.name;
    if (typeof error.code === "string") normalized.code = error.code;
    return normalized;
  }
  return error;
}

function clean(value) {
  if (value === undefined) return undefined;
  if (Array.isArray(value)) return value.map((item) => (item === undefined ? null : clean(item)));
  if (value && typeof value === "object") {
    if (typeof value.name === "string" && typeof value.message === "string") {
      throw value;
    }
    return Object.fromEntries(
      Object.entries(value)
        .filter(([, item]) => item !== undefined)
        .map(([key, item]) => [key, clean(item)]),
    );
  }
  return value;
}

export async function run(input, importOriginal) {
  const load = (name) => importOriginal(name);
  switch (input.op) {
    case "parseDockerfile": {
      const mod = await load("detectors/container/parse-dockerfile.js");
      return mod.parseDockerfile(input.text);
    }
    case "logicalLines": {
      const mod = await load("detectors/container/parse-dockerfile.js");
      return mod.logicalLines(input.text);
    }
    case "parseDockerfileBuild": {
      const mod = await load("detectors/container/parse-dockerfile.js");
      return mod.parseDockerfileBuild(input.text, input.resolveDefaults !== false);
    }
    case "parseCompose": {
      const mod = await load("detectors/container/parse-compose.js");
      return mod.parseCompose(input.text);
    }
    case "parseDatabaseCompose": {
      const mod = await load("detectors/database/parse-compose.js");
      return mod.parseDatabaseCompose(input.text);
    }
    case "parseDevcontainer": {
      const mod = await load("detectors/container/parse-devcontainer.js");
      return mod.parseDevcontainer(input.text);
    }
    case "parseManifestImages": {
      const mod = await load("detectors/container/parse-manifest.js");
      return mod.parseManifestImages(input.text);
    }
    case "imageReference": {
      const mod = await load("detectors/container/parse-image.js");
      const result = mod.parseImageReference(input.value);
      return result ?? undefined;
    }
    case "imageLifecycle": {
      const parseImage = await load("detectors/container/parse-image.js");
      const mod = await load("detectors/container/image-lifecycle.js");
      const rules = await mod.loadImageRules();
      return mod.imageLifecycle(parseImage.parseImageReference(input.value), rules);
    }
    case "imageDistribution": {
      const parseImage = await load("detectors/container/parse-image.js");
      const mod = await load("detectors/container/os-packages.js");
      const image = parseImage.parseImageReference(input.value);
      return (image && mod.imageDistribution(image)) ?? undefined;
    }
    case "distributionRule": {
      const mod = await load("detectors/container/os-packages.js");
      const data = await mod.loadDistributionData();
      return mod.distributionRule(data.rules, input.distribution, input.name, input.version) ?? undefined;
    }
    case "judgeDockerfilePackages": {
      const mod = await load("detectors/container/os-packages.js");
      const data = await mod.loadDistributionData();
      const result = mod.judgeDockerfilePackages(input.contents, input.path, data);
      return { findings: result.findings.map(normalizeFinding), unclassified: result.unclassified };
    }
    case "judgeInstalledPackages": {
      const mod = await load("detectors/container/os-packages.js");
      const rootfs = await load("detectors/container/rootfs.js");
      const data = await mod.loadDistributionData();
      return withTempFiles(input.files, async (root) => {
        const snapshot = await rootfs.readRootfs(root);
        const result = mod.judgeInstalledPackages(
          snapshot?.packages ?? { installed: [], unread: [] },
          snapshot?.osRelease,
          data,
        );
        return { findings: result.findings.map(normalizeFinding), unclassified: result.unclassified };
      });
    }
    case "packageClaimVerdict": {
      const mod = await load("detectors/container/package-claims.js");
      const result = mod.packageClaimVerdict(input.claims ?? [], input.facts);
      if (result === undefined) return undefined;
      if (result === null) return null;
      return result;
    }
    case "parseRpmDatabase": {
      const mod = await load("detectors/container/rpmdb.js");
      return mod.parseRpmDatabase(Buffer.from(input.base64, "base64"));
    }
    case "parseOsRelease": {
      const mod = await load("detectors/container/rootfs.js");
      return mod.parseOsRelease(input.text) ?? undefined;
    }
    case "parseNodeVersionHeader": {
      const mod = await load("detectors/container/rootfs.js");
      return mod.parseNodeVersionHeader(input.text) ?? undefined;
    }
    case "parseGoVersion": {
      const mod = await load("detectors/container/rootfs.js");
      return mod.parseGoVersion(input.text) ?? undefined;
    }
    case "parseJavaRelease": {
      const mod = await load("detectors/container/rootfs.js");
      return mod.parseJavaRelease(input.text) ?? undefined;
    }
    case "readRootfs": {
      const mod = await load("detectors/container/rootfs.js");
      return withTempFiles(input.files, async (root) => (await mod.readRootfs(root)) ?? null);
    }
    case "githubActions.analyze": {
      const mod = await load("detectors/github-actions.js");
      return withTempFiles(input.files, async (root) => {
        try {
          const analysis = await new mod.GitHubActionsDetector().analyze({ root });
          return {
            findings: analysis.findings.map(normalizeFinding),
            unclassified: analysis.unclassified ?? [],
          };
        } catch (error) {
          throw normalizeRootError(error, root);
        }
      });
    }
    case "githubActions.parseActionReferences": {
      const mod = await load("detectors/github-actions.js");
      return mod.parseActionReferences(input.text);
    }
    case "githubActions.actionRuleIndex": {
      const mod = await load("detectors/github-actions.js");
      return Object.fromEntries(mod.actionRuleIndex(input.rules));
    }
    case "githubActions.matchingActionRule": {
      const mod = await load("detectors/github-actions.js");
      return mod.matchingActionRule(input.rules, input.version) ?? undefined;
    }
    case "githubActions.loadShaRegistry": {
      const mod = await load("detectors/github-actions.js");
      const map = await mod.loadShaRegistry(async (file) => {
        if (!(file in (input.data ?? {}))) throw new Error(`missing ${file}`);
        return input.data[file];
      });
      return Object.fromEntries([...map].map(([action, versions]) => [action, Object.fromEntries(versions)]));
    }
    case "githubActions.reference": {
      const mod = await load("detectors/github-actions-reference.js");
      if (input.fn === "commentVersion") return mod.resolveReference ? undefined : undefined;
      if (input.fn === "withCommentVersion") return mod.withCommentVersion(input.comment, input.version);
      if (input.fn === "resolveReference") {
        const versions = input.versions === undefined ? undefined : new Map(Object.entries(input.versions));
        return mod.resolveReference(input.ref, input.comment, versions) ?? undefined;
      }
      return mod.resolveReference(input.ref, input.comment, undefined) ?? undefined;
    }
    case "runSteps.shellCommands": {
      const mod = await load("detectors/github-actions-run-commands.js");
      return mod.shellCommands(input.script);
    }
    case "runSteps.commandVersions": {
      const mod = await load("detectors/github-actions-run-steps.js");
      return mod.commandVersions(input.words).map((entry) => ({
        component: entry.source.component,
        runtime: entry.source.runtime,
        registry: entry.source.registry,
        purl: entry.source.purl,
        value: entry.value,
      }));
    }
    case "runSteps.dockerImage": {
      const mod = await load("detectors/github-actions-run-steps.js");
      return mod.dockerImage(input.words) ?? undefined;
    }
    case "workflow.commandsOnLine": {
      const mod = await load("detectors/github-actions-workflow-commands.js");
      return mod.commandsOnLine(input.script);
    }
    case "workflow.workflowRunLines": {
      const mod = await load("detectors/github-actions-workflow-commands.js");
      return mod.workflowRunLines(input.contents, input.composite === true);
    }
    case "workflow.workflowRunScripts": {
      const mod = await load("detectors/github-actions-workflow-commands.js");
      return mod.workflowRunScripts(input.contents);
    }
    case "workflow.workflowCommandFindings": {
      const mod = await load("detectors/github-actions-workflow-commands.js");
      return withTempFiles(input.files, async (root) =>
        (await mod.workflowCommandFindings(root)).map(normalizeFinding),
      );
    }
    case "node.setupNodeVersions": {
      const mod = await load("detectors/github-actions-node.js");
      return mod.setupNodeVersions(input.contents);
    }
    case "node.setupRuntimeVersions": {
      const mod = await load("detectors/github-actions-node.js");
      return mod.setupRuntimeVersions(input.contents, input.runtime);
    }
    case "node.classifyNodeVersion": {
      const mod = await load("detectors/github-actions-node.js");
      return mod.classifyNodeVersion(input.value);
    }
    case "runtime.actionRuntime": {
      const mod = await load("detectors/github-actions-runtime.js");
      const result = mod.actionRuntime(input.contents);
      return result ? { node: result.node.value, line: result.line } : undefined;
    }
    case "actionTree.analyze": {
      const mod = await load("detectors/github-actions.js");
      const tree = await load("action-tree.js");
      return withTempFiles(input.files, async (root) => {
        const original = globalThis.fetch;
        globalThis.fetch = fakeGitHub(input.actions, input.fail === true);
        try {
          const source = { cacheDirectory: path.join(root, "cache"), noCache: input.noCache === true };
          const analysis = await tree.actionTreeDetector(mod.githubActionsDetector, source).analyze({ root });
          return {
            findings: analysis.findings.map(normalizeFinding),
            unclassified: analysis.unclassified ?? [],
          };
        } finally {
          globalThis.fetch = original;
        }
      });
    }
    case "jobDeadlines": {
      const mod = await load("job-deadlines.js");
      return withTempFiles(input.files, async (root) => {
        const result = await mod.withJobDeadlines({ ...input.result, root });
        return result.jobs ?? null;
      });
    }
    case "lineage.inputs": {
      const mod = await load("lineage/inputs.js");
      return withTempFiles(input.files, (root) => mod.readLineageInputs(root));
    }
    case "lineage.repository": {
      const mod = await load("lineage/index.js");
      const render = await load("lineage/render.js");
      return withTempFiles(input.files, async (root) => {
        const result = await mod.repositoryLineage(root);
        return {
          result,
          text: render.renderLineageText(result),
          mermaid: render.renderLineageMermaid(result),
        };
      });
    }
    case "lineage.build": {
      const mod = await load("lineage/index.js");
      const imageRules = await load("detectors/container/image-lifecycle.js");
      const rules = await imageRules.loadImageRules();
      return mod.buildImageLineage(input.repositories, rules);
    }
    case "lineage.registry": {
      const mod = await load("lineage/index.js");
      const registry = await load("lineage/registry.js");
      const imageRules = await load("detectors/container/image-lifecycle.js");
      const rules = await imageRules.loadImageRules();
      const offline = mod.buildImageLineage(input.sources, rules);
      const tags = await registry.resolveLineageDigests(offline, mockRegistryTransport(input.responses));
      const tagsJson = Object.fromEntries([...tags].map(([key, value]) => [key, value]));
      return { tags: tagsJson, result: mod.buildImageLineage(input.sources, rules, tags) };
    }
    default:
      throw new Error(`unknown workflow-detectors op: ${input.op}`);
  }
}
