export async function run(input, importOriginal) {
  const { op } = input;
  if (op === "validateConfig") {
    const { validateConfig } = await importOriginal("config.js");
    const args = input.filePath === undefined ? [input.raw] : [input.raw, input.filePath];
    return validateConfig(...args);
  }
  if (op === "validateConfigText") {
    const { validateConfig } = await importOriginal("config.js");
    const args = input.filePath === undefined ? [JSON.parse(input.text)] : [JSON.parse(input.text), input.filePath];
    return JSON.stringify(validateConfig(...args));
  }
  if (op === "checkedResultText") {
    const { checkedResult } = await importOriginal("agent-drivers/result.js");
    return JSON.stringify(checkedResult(JSON.parse(input.text)));
  }
  if (op === "patternSource") {
    const { patternToRegExp } = await importOriginal("config.js");
    return patternToRegExp(input.pattern).source;
  }
  if (op === "matchesIgnore") {
    const { matchesIgnorePattern } = await importOriginal("config.js");
    return matchesIgnorePattern(input.patterns, input.path);
  }
  if (op === "applyIgnore") {
    const { applyIgnore } = await importOriginal("config.js");
    return applyIgnore(input.result, input.patterns);
  }
  if (op === "kube") {
    const { parseKubeVersion } = await importOriginal("kube-release.js");
    return parseKubeVersion(input.value);
  }
  if (op === "riskScore") {
    const { riskScore } = await importOriginal("domain.js");
    return riskScore(input.finding, input.today, ...(input.advisories === undefined ? [] : [input.advisories]));
  }
  if (op === "isPulledIn") {
    const { isPulledIn } = await importOriginal("domain.js");
    return isPulledIn(input.binding);
  }
  if (op === "agentCell") {
    const { default: _ } = { default: null };
    const mod = await importOriginal("agent-pr.js");
    // cell is not exported; clear and normalize are covered through renderAgentSection.
    return mod.parseAgentAuthors(input.value);
  }
  if (op === "parseAgentAuthors") {
    const { parseAgentAuthors } = await importOriginal("agent-pr.js");
    return [...parseAgentAuthors(input.value)].sort();
  }
  if (op === "matchesAgent") {
    const { parseAgentAuthors, matchesAgentAuthor } = await importOriginal("agent-pr.js");
    const authors = parseAgentAuthors(input.authors);
    return matchesAgentAuthor(input.login, authors);
  }
  if (op === "renderAgentSection") {
    const { renderAgentSection } = await importOriginal("agent-pr.js");
    return renderAgentSection(input.findings, input.attribution);
  }
  if (op === "agentInstructions") {
    const mod = await importOriginal("agent-instructions.js");
    if (input.call === "withAgentSection") return mod.withAgentSection(input.existing);
    if (input.call === "updateSection") return mod.updateSection(input.existing, input.block, input.begin, input.end);
    if (input.call === "renderDiff") return mod.renderDiff(input.file, input.before, input.after);
    if (input.call === "constants") return { sectionBegin: mod.SECTION_BEGIN, sectionEnd: mod.SECTION_END, agentSection: mod.AGENT_SECTION };
    throw new Error("unknown agentInstructions call");
  }
  if (op === "offingError") {
    const mod = await importOriginal("offing-error.js");
    const config = await importOriginal("config.js");
    let error;
    if (input.kind === "offing") error = new mod.OffingError(input.code, input.message ?? "boom");
    else if (input.kind === "config") error = new config.ConfigError(input.message ?? "bad");
    else if (input.kind === "ebb") {
      const { EbbError } = await import("../.original/node_modules/@velella/ebb/dist/src/errors.js");
      error = new EbbError(input.code, input.message ?? "x");
    } else if (input.kind === "purl") {
      const { PurlError } = await import("../.original/node_modules/@velella/ebb/dist/src/purl.js");
      error = new PurlError("bad");
    } else if (input.kind === "dataPin") {
      const modData = await import("../.original/node_modules/@velella/ebb/dist/src/data-source.js");
      error = new modData.DataPinError("x", Boolean(input.malformed));
    } else if (input.kind === "plain") error = new Error(input.message ?? "boom");
    else if (input.kind === "string") error = "text";
    return mod.classifyError(error);
  }
  if (op === "errorTables") {
    const mod = await importOriginal("offing-error.js");
    return {
      exitCodes: mod.EXIT_CODES,
      errorCodes: mod.ERROR_CODES,
      defaultReasons: mod.DEFAULT_REASONS,
      kinds: Object.keys(mod.ERROR_CODES).map((code) => [code, mod.failureClassOf(code)]),
    };
  }
  if (op === "configAction") {
    const { parseActionKey } = await importOriginal("config-action.js");
    const invalid = (message) => { throw new Error(message); };
    if (input.value && typeof input.value === "object" && input.value.__undefined) return parseActionKey(undefined, invalid);
    return parseActionKey(input.value, invalid);
  }
  if (op === "autopilotConfig") {
    const { parseAutopilotConfig } = await importOriginal("autopilot/limits/config.js");
    return parseAutopilotConfig(input.value);
  }
  if (op === "autopilotScope") {
    const { parseAutopilotConfig } = await importOriginal("autopilot/limits/config.js");
    const { createPathScope, permitsCodemodPatches } = await importOriginal("autopilot/limits/scope.js");
    const config = parseAutopilotConfig(input.config);
    const permits = createPathScope(config, input.packets ?? [], input.testFiles ?? []);
    const result = { paths: input.paths.map((path) => [path, permits(path)]) };
    if (input.patches) result.patches = permitsCodemodPatches(input.patches, permits, (text) => input.secrets.includes(text));
    return result;
  }
  if (op === "secrets") {
    const { secretRanges, redact, childEnvironments } = await importOriginal("autopilot/limits/secrets.js");
    if (input.call === "secretRanges") return secretRanges(input.text, input.values);
    if (input.call === "redact") return redact(input.text, input.values);
    const env = childEnvironments(input.source, input.driver, input.secretEnv);
    return {
      agent: env.agent,
      tests: env.tests,
      containsSecret: input.probes.map((text) => env.containsSecret(text)),
      redact: input.probes.map((text) => env.redact(text)),
    };
  }
  if (op === "pullWindow") {
    const { windowRefusal } = await importOriginal("pull-request-limits.js");
    const result = windowRefusal(input.window, new Date(input.now));
    return result === undefined ? undefined : { refusal: result };
  }
  if (op === "pullOpening") {
    const { openingRefusal } = await importOriginal("pull-request-limits.js");
    const requests = [];
    const list = async (path) => {
      requests.push(path);
      const response = input.responses[path];
      if (response === undefined) throw new Error("unexpected request " + path);
      return response;
    };
    const result = await openingRefusal(input.limits, input.repository, list, new Date(input.now));
    return { result: result === undefined ? null : result, requests };
  }
  if (op === "parsePullRequests") {
    const { parsePullRequestLimits } = await importOriginal("pull-request-limits.js");
    return parsePullRequestLimits(input.value, (key, expected) => {
      throw new Error(`Invalid ${key} in x: expected ${expected}.`);
    });
  }
  if (op === "i18n") {
    const mod = await importOriginal("i18n.js");
    if (input.call === "t") {
      mod.setLanguage(input.lang);
      const result = input.values === undefined ? mod.t(input.message) : mod.t(input.message, input.values);
      return result;
    }
    if (input.call === "environmentLanguage") return mod.environmentLanguage(input.env);
    if (input.call === "takeLanguageFlag") {
      const result = mod.takeLanguageFlag(input.args, input.limit);
      return result.flag === undefined ? { args: result.args } : result;
    }
    if (input.call === "isTranslatable") return mod.isTranslatable(input.args, input.known);
    if (input.call === "languages") return mod.LANGUAGES;
    throw new Error("unknown i18n call");
  }
  if (op === "catalogDigest") {
    const { createHash } = await import("node:crypto");
    const mod = await importOriginal("i18n.js");
    const result = {};
    for (const [language, catalog] of Object.entries(mod.CATALOGS)) {
      const entries = Object.entries(catalog).sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0));
      const canonical = entries.map(([key, value]) => `${key}\u0000${value}`).join("\u0002");
      result[language] = { count: entries.length, digest: createHash("sha256").update(canonical).digest("hex") };
    }
    return result;
  }
  if (op === "mcp") {
    const mod = await importOriginal("mcp/limit.js");
    if (input.call === "estimateTokens") return mod.estimateTokens(input.text);
    if (input.call === "serialized") return mod.serialized(input.value);
    if (input.call === "clipText") return mod.clipText(input.text, input.limit);
    if (input.call === "clipTextJson") return JSON.stringify(mod.clipText(input.text, input.limit));
    if (input.call === "limitToolAnswerJson") {
      const answer = structuredClone(input.answer);
      mod.limitToolAnswer(answer, input.schema, input.hint);
      return mod.serialized(answer);
    }
    if (input.call === "limitToolAnswer") {
      const answer = structuredClone(input.answer);
      mod.limitToolAnswer(answer, input.schema, input.hint);
      return answer;
    }
    if (input.call === "constants") return { max: mod.MAX_TOOL_TOKENS, marker: mod.TRUNCATION_MARKER };
    throw new Error("unknown mcp call");
  }
  if (op === "whyRed") {
    const mod = await importOriginal("why-red.js");
    if (input.call === "redCauses") return mod.redCauses(input.files, input.findings);
    if (input.call === "whyRedText") return mod.whyRedText(input.causes);
    throw new Error("unknown whyRed call");
  }
  if (op === "initHooksPure") {
    const mod = await importOriginal("init-hooks.js");
    if (input.call === "hookBlock") return mod.hookBlock(input.gate, input.chain);
    if (input.call === "withHookBlock") return mod.withHookBlock(input.existing, input.gate, input.chain);
    if (input.call === "constants") return { begin: mod.HOOK_BEGIN, end: mod.HOOK_END };
    throw new Error("unknown initHooks call");
  }
  if (op === "agentResult") {
    const mod = await importOriginal("agent-drivers/result.js");
    if (input.call === "record") return mod.record(input.value) === undefined ? undefined : mod.record(input.value);
    if (input.call === "numberOrNull") return mod.numberOrNull(input.value, input.integer);
    if (input.call === "validPaths") return mod.validPaths(input.value);
    if (input.call === "checkedResult") return mod.checkedResult(input.value);
    throw new Error("unknown agentResult call");
  }
  if (op === "resolvePointer") {
    const { resolvePointer } = await importOriginal("mcp/output-schema.js");
    const result = resolvePointer(input.document, input.pointer);
    if (input.json) return result === undefined ? undefined : JSON.stringify(result);
    return result;
  }
  if (op === "json") {
    const value = JSON.parse(input.text);
    if (input.call === "typeof") return typeof value;
    if (input.call === "serialized") return JSON.stringify(value);
    throw new Error("unknown json call");
  }
  if (op === "boundaryGithubRequest") {
    const { githubRequest } = await importOriginal("action-fix-pr.js");
    const originalFetch = globalThis.fetch;
    const requests = [];
    const response = input.response;
    globalThis.fetch = async (requestUrl, init) => {
      const url = new URL(String(requestUrl));
      requests.push({ method: init?.method ?? "GET", path: url.pathname + url.search });
      return Response.json(response);
    };
    try {
      const apiUrl = typeof input.apiUrl === "string" ? input.apiUrl : "https://api.github.com";
      const target = { apiUrl, repository: "o/r", token: "t" };
      const result = await githubRequest(target, input.method ?? "GET", input.path ?? "/repos/o/r", input.body);
      return { requests, result };
    } finally {
      globalThis.fetch = originalFetch;
    }
  }
  if (op === "boundaryFindPullRequest") {
    const { findPullRequest } = await importOriginal("action-fix-pr.js");
    const originalFetch = globalThis.fetch;
    const requests = [];
    const pulls = input.pulls;
    globalThis.fetch = async (requestUrl) => {
      const url = new URL(String(requestUrl));
      requests.push({ method: "GET", path: url.pathname + url.search });
      return Response.json(pulls);
    };
    try {
      const pull = await findPullRequest(
        { apiUrl: "https://api.github.com", repository: "o/r", token: "t" },
        input.branch,
      );
      return { requests, pull: pull ?? null };
    } finally {
      globalThis.fetch = originalFetch;
    }
  }
  if (op === "boundaryUpsert") {
    const { upsertFixPullRequest } = await importOriginal("action-fix-pr.js");
    const originalFetch = globalThis.fetch;
    const requests = [];
    const response = input.response;
    globalThis.fetch = async (requestUrl, init) => {
      const url = new URL(String(requestUrl));
      const body = typeof init?.body === "string" ? JSON.parse(init.body) : null;
      requests.push({ method: init?.method ?? "GET", path: url.pathname, body });
      return Response.json(response);
    };
    try {
      const existing = input.existing ?? undefined;
      const outcome = await upsertFixPullRequest(
        { apiUrl: "https://api.github.com", repository: "o/r", token: "t" },
        { baseBranch: "main" },
        input.branch,
        input.body,
        0,
        existing,
        { title: input.title },
      );
      return { requests, outcome };
    } finally {
      globalThis.fetch = originalFetch;
    }
  }
  if (op === "boundaryLimitRefusal") {
    const { limitRefusal } = await importOriginal("action-fix-pr.js");
    const fs = await import("node:fs");
    const os = await import("node:os");
    const path = await import("node:path");
    const root = fs.mkdtempSync(path.join(os.tmpdir(), "offing-boundary-limit-"));
    fs.writeFileSync(path.join(root, ".offing.json"), JSON.stringify(input.config));
    const originalFetch = globalThis.fetch;
    const requests = [];
    const pulls = input.pulls;
    globalThis.fetch = async (requestUrl) => {
      const url = new URL(String(requestUrl));
      requests.push({ method: "GET", path: url.pathname + url.search });
      return Response.json(pulls);
    };
    try {
      const existing = input.existing ?? undefined;
      const reason = await limitRefusal(
        { apiUrl: "https://api.github.com", repository: "o/r", token: "t" },
        root,
        existing,
      );
      return { requests, reason: reason ?? null };
    } finally {
      globalThis.fetch = originalFetch;
      fs.rmSync(root, { recursive: true, force: true });
    }
  }
  if (op === "upgradePure") {
    const mod = await importOriginal("upgrade/publish.js");
    if (input.call === "writeChanges") return mod.writeChanges(input.root, input.changes);
    throw new Error("unknown upgradePure call");
  }
  throw new Error(`unknown settings op ${op}`);
}
