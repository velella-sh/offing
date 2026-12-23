import { isBuiltin } from "node:module";

/** What a guard answer adds so an agent can apply the reviewed replacement without a human. */
export interface FixHint {
  /** A release line of the runtime or action to write instead, from Ebb's data. */
  suggestedVersion?: string;
  /** A shell command that swaps an npm or PyPI package for its reviewed replacement. Offing never runs it. */
  fixCommand?: string;
}

type Hinted = { ruleId: string; replacement?: string | null | undefined };

const MAX_COMMAND_LENGTH = 500;
// Lowercase registry names only: it keeps the command shell-safe and rejects API names such as `URL`.
const PACKAGE_NAME = /^(?:@[a-z0-9~][a-z0-9._~-]*\/)?[a-z0-9~][a-z0-9._~-]*$/;
/** Replacement words that name a platform API or a tag, not a package to install. */
const NOT_A_PACKAGE = new Set(["fetch", "latest"]);
// shortcut: always npm or pip; pick pnpm, yarn or uv once a check can see the repository's lockfile.
const MANAGERS: Record<string, [string, string]> = {
  npm: ["npm uninstall", "npm install"],
  pypi: ["pip uninstall -y", "pip install"],
};
const RUNTIMES: [RegExp, string][] = [
  [/^(?:nodejs\.runtime|container\.node)\./, "pkg:generic/nodejs"],
  [/^(?:python\.runtime|container\.python)\./, "pkg:generic/python"],
];

export function packageFixCommand(purl: string, replacement: string | null | undefined): string | undefined {
  const match = /^pkg:(npm|pypi)\/([^?#]+)/.exec(purl);
  const manager = MANAGERS[match?.[1] ?? ""];
  if (!manager || !replacement) return undefined;
  const name = (match?.[2] ?? "").replace(/^%40/i, "@").replace(/(?<=.)@.*$/, "");
  if (![name, replacement].every((value) => PACKAGE_NAME.test(value))) return undefined;
  if (name === replacement || NOT_A_PACKAGE.has(replacement) || isBuiltin(replacement)) return undefined;
  const command = `${manager[0]} ${name} && ${manager[1]} ${replacement}`;
  return command.length > MAX_COMMAND_LENGTH ? undefined : command;
}

async function rulePurl(ruleId: string): Promise<string | undefined> {
  if (!/^(?:npm|python)\.package\./.test(ruleId)) return undefined;
  const { bundledRules } = await import("./ebb-data.js");
  return (await bundledRules()).find((rule) => rule.id === ruleId)?.purl;
}

async function suggestedVersion({ ruleId, replacement }: Hinted): Promise<string | undefined> {
  if (ruleId.startsWith("github-actions.")) return /@(v\d+(?:\.\d+)*)/.exec(replacement ?? "")?.[1];
  const runtime = RUNTIMES.find(([prefix]) => prefix.test(ruleId))?.[1];
  if (runtime === undefined) return undefined;
  const { recommendVersion } = await import("./recommend.js");
  return (await recommendVersion({ name: runtime })).recommended;
}

/** The hint for one finding; `purl` is the checked package when the caller already knows it. */
export async function fixHint(finding: Hinted, purl?: string): Promise<FixHint> {
  const target = purl ?? (await rulePurl(finding.ruleId));
  const command = target === undefined ? undefined : packageFixCommand(target, finding.replacement);
  const version = await suggestedVersion(finding);
  return {
    ...(version === undefined ? {} : { suggestedVersion: version }),
    ...(command === undefined ? {} : { fixCommand: command }),
  };
}

export function withFixHints<T extends Hinted>(findings: readonly T[]): Promise<(T & FixHint)[]> {
  return Promise.all(findings.map(async (finding) => ({ ...finding, ...(await fixHint(finding)) })));
}

/** The hook feedback lines for a hint, indented under its finding. */
export function fixHintLines(finding: FixHint): string[] {
  return [
    ...(finding.suggestedVersion === undefined ? [] : [`   Suggested version: ${finding.suggestedVersion}`]),
    ...(finding.fixCommand === undefined ? [] : [`   Run: ${finding.fixCommand}`]),
  ];
}
