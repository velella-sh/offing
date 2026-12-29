import { getActiveData } from "./ebb-data.js";
import { type RegistryV2Rule, validateRegistryV2 } from "@velella/ebb/registry";

import type { Finding, SourceLanguage, SourceLocation } from "./domain.js";
import { languageFor } from "./source-files.js";
import {
  type RuntimeRegistry,
  type SnippetProjectFile,
  snippetRuntimeSummary,
  snippetTargetDeclarations,
} from "./snippet-runtime.js";
import { moduleMatches } from "./usage/module-matches.js";
import { analyzeGuardSymbols, parsedUsages } from "./usage/parsers.js";

const detectorByRegistry = {
  nodejs: "npm",
  python: "python",
  go: "go",
  java: "java",
  dotnet: "dotnet",
} as const;

type Registry = keyof typeof detectorByRegistry;

const registryByLanguage: Partial<Record<SourceLanguage, Registry>> = {
  javascript: "nodejs",
  typescript: "nodejs",
  python: "python",
  go: "go",
  java: "java",
  csharp: "dotnet",
};

const rulesByData = new WeakMap<Awaited<ReturnType<typeof getActiveData>>, Map<Registry, RegistryV2Rule[]>>();

async function usageRules(registry: Registry): Promise<RegistryV2Rule[]> {
  const data = await getActiveData();
  let byRuntime = rulesByData.get(data);
  if (!byRuntime) {
    byRuntime = new Map();
    rulesByData.set(data, byRuntime);
  }
  const cached = byRuntime.get(registry);
  if (cached) return cached;
  const { rules } = validateRegistryV2(await data.read(`registry/${registry}.json`));
  const applicable = rules.filter(
    (rule) => (rule.event === "deprecated" || rule.event === "removed") && rule.usage?.length,
  );
  byRuntime.set(registry, applicable);
  return applicable;
}

function symbolFinding(rule: RegistryV2Rule, location: SourceLocation, registry: Registry): Finding {
  const { id, title, summary, severity, replacement, deadline, migration, requires, sources } = rule;
  return {
    id: `${id}:${location.path}:${location.line}:${location.column}`,
    ruleId: id,
    detector: detectorByRegistry[registry],
    confidence: "exact",
    title,
    summary,
    severity,
    location,
    ...(replacement === undefined ? {} : { replacement }),
    ...(deadline === undefined ? {} : { deadline }),
    ...(migration === undefined ? {} : { migration }),
    ...(requires === undefined ? {} : { requires }),
    sources,
  };
}

async function guardFindings(
  path: string,
  content: string,
  language: SourceLanguage,
  registry: RuntimeRegistry,
  rules: readonly RegistryV2Rule[],
  project?: SnippetProjectFile,
): Promise<Finding[]> {
  const symbols = await analyzeGuardSymbols(path, content);
  if (!symbols) return [];
  const declarations = project ? snippetTargetDeclarations(language, project) : [];
  const findings = new Map<string, Finding>();
  for (const rule of rules) {
    const runtime = project ? snippetRuntimeSummary(registry, rule, project.path, declarations) : undefined;
    for (const matcher of rule.usage ?? []) {
      if (matcher.language !== language) continue;
      const matches =
        matcher.kind === "import"
          ? symbols.imports.filter(({ module }) => moduleMatches(module, matcher.module, language))
          : matcher.kind === "call"
            ? symbols.invocations.filter(({ candidates }) =>
                matcher.targets.some((target) => candidates.includes(`${matcher.module}.${target}`)),
              )
            : [];
      for (const { line, column } of matches) {
        const finding = symbolFinding(rule, { path, line, column }, registry);
        findings.set(finding.id, runtime ? { ...finding, summary: `${finding.summary} ${runtime}` } : finding);
      }
    }
  }
  return [...findings.values()];
}

/** One usage can match both `<id>` (deprecated) and `<id>.removed`; the removal says more, so keep only that one. */
function withoutSuperseded(findings: Finding[]): Finding[] {
  const ids = new Set(findings.map((finding) => finding.id));
  return findings.filter(
    ({ ruleId, location }) => !ids.has(`${ruleId}.removed:${location.path}:${location.line}:${location.column}`),
  );
}

export async function snippetSymbolFindings(
  path: string,
  content: string,
  event?: "removed",
  project?: SnippetProjectFile,
): Promise<Finding[]> {
  const language = languageFor(path);
  const registry = language && registryByLanguage[language];
  if (!language || !registry) return [];
  const candidates = await usageRules(registry);
  const rules = event ? candidates.filter((rule) => rule.event === event) : candidates;
  if (registry !== "nodejs" && registry !== "python")
    return withoutSuperseded(await guardFindings(path, content, language, registry, rules, project));
  const matches = await parsedUsages(
    { absolutePath: path, path, language },
    content,
    rules.map((rule) => ({ id: rule.id, matchers: rule.usage ?? [] })),
  );
  return withoutSuperseded(
    rules.flatMap((rule) =>
      (matches?.get(rule.id) ?? []).map(({ location }) => symbolFinding(rule, location, registry)),
    ),
  );
}
