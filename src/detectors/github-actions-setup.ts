import { versContains } from "@velella/ebb/purl";
import { validateRegistryV2 } from "@velella/ebb/registry";
import type { RegistryV2Rule } from "@velella/ebb/registry";

import { loadDataFile } from "../ebb-data.js";
import { ruleFinding } from "../rule-finding.js";
import type { DetectorFinding, DetectorUnclassifiedReference } from "../sdk.js";
import { matrixNote } from "./github-actions-matrix.js";
import { classifyNodeVersion, setupRuntimeVersions } from "./github-actions-node.js";
import type { SetupInput, SetupNodeVersion } from "./github-actions-node.js";
import { jdkRuleVersion, parseJdkVersion } from "./java/jdk-version.js";

/** What installs a runtime, and the rules that judge the version it installs. */
export interface RuntimeSource {
  component: string;
  runtime: string;
  registry: string;
  purl: string;
  /** Rewrites the written version into the plain form `classifyNodeVersion` reads. */
  plain?: (value: string) => string;
}

type SetupAction = SetupInput & RuntimeSource;

function setupAction(component: string, key: string, rest: Omit<SetupAction, "action" | "component" | "key">) {
  return { component, key, action: new RegExp(`^${component}@`, "i"), ...rest };
}

/** setup-java also takes `1.8`, `21.0.2+13` and `17-ea`; its rules are per feature release. */
function javaPlain(value: string): string {
  const major = parseJdkVersion(value.replace(/(?:\.x|[-+].*)$/i, ""))?.major;
  return major === undefined ? value : jdkRuleVersion(major);
}

const SETUP_ACTIONS: readonly SetupAction[] = [
  setupAction("actions/setup-go", "go-version", {
    runtime: "Go",
    registry: "registry/go.json",
    purl: "pkg:generic/golang",
  }),
  setupAction("actions/setup-java", "java-version", {
    runtime: "JDK",
    registry: "registry/java.json",
    purl: "pkg:generic/java",
    plain: javaPlain,
  }),
  setupAction("ruby/setup-ruby", "ruby-version", {
    runtime: "Ruby",
    registry: "registry/ruby.json",
    purl: "pkg:generic/ruby",
    plain: (value) => value.replace(/^ruby-/, "").replace(/p\d+$/, ""),
  }),
  setupAction("shivammathur/setup-php", "php-version", {
    runtime: "PHP",
    registry: "registry/php.json",
    purl: "pkg:generic/php",
  }),
  setupAction("erlef/setup-beam", "elixir-version", {
    runtime: "Elixir",
    registry: "registry/elixir.json",
    purl: "pkg:generic/elixir",
  }),
  setupAction("erlef/setup-beam", "otp-version", {
    runtime: "Erlang/OTP",
    registry: "registry/elixir.json",
    purl: "pkg:generic/erlang",
    // OTP versions may carry an `OTP-` prefix and a fourth part, such as `OTP-25.3.2.7`.
    plain: (value) => value.replace(/^OTP-/i, "").replace(/^(\d+\.\d+\.\d+)(?:\.\d+)+$/, "$1"),
  }),
  setupAction("oven-sh/setup-bun", "bun-version", {
    runtime: "Bun",
    registry: "registry/deno.json",
    purl: "pkg:generic/bun",
  }),
  setupAction("denoland/setup-deno", "deno-version", {
    runtime: "Deno",
    registry: "registry/deno.json",
    purl: "pkg:generic/deno",
  }),
];

/** Inputs that name a version file or the runner's own runtime; the ecosystem detectors read those files. */
const NOT_A_VERSION = new Set(["default", ".ruby-version", ".tool-versions"]);

/** One entry per written version: setup-java also takes a block scalar with one version per line. */
function versions(contents: string, setup: SetupAction): SetupNodeVersion[] {
  return setupRuntimeVersions(contents, setup).flatMap((entry) =>
    entry.value.includes("\n")
      ? entry.value.split("\n").flatMap((value, index) => {
          const text = value.trim();
          const line = entry.line + index + 1;
          return text
            ? [
                {
                  ...entry,
                  value: text,
                  line,
                  expression: text.includes("${{"),
                },
              ]
            : [];
        })
      : [entry],
  );
}

export function judgeRuntimeVersion(
  setup: RuntimeSource,
  entry: SetupNodeVersion,
  path: string,
  rules: readonly RegistryV2Rule[],
): { finding?: DetectorFinding; reason?: string } {
  if (entry.expression)
    return {
      reason: "the version is an expression, which Offing does not evaluate",
    };
  const version = classifyNodeVersion(setup.plain ? setup.plain(entry.value) : entry.value);
  if (version.kind === "unclassified")
    return {
      reason: `"${entry.value}" is not a plain version, so Offing does not read it`,
    };
  const covers = (rule: RegistryV2Rule, value: string) => versContains(rule.vers, value);
  const rule = rules.find((item) => covers(item, version.lowest) && covers(item, version.highest));
  if (rule) {
    const summary = `${path} installs ${setup.runtime} ${entry.value} with ${setup.component}${matrixNote(entry.combinations)}. ${rule.summary}`;
    return { finding: ruleFinding(rule, path, entry.line, summary) };
  }
  return rules.some((item) => covers(item, version.lowest) || covers(item, version.highest))
    ? {
        reason: `"${entry.value}" is a floating release line that spans supported and unsupported versions`,
      }
    : {};
}

/** Judges the version inputs of the setup actions with the same runtime rules as the ecosystem detectors. */
export async function judgeSetupActions(
  contents: string,
  path: string,
  findings: DetectorFinding[],
  unclassified: DetectorUnclassifiedReference[],
): Promise<void> {
  const seen = new Set<string>();
  for (const setup of SETUP_ACTIONS) {
    if (!contents.toLowerCase().includes(setup.component)) continue;
    const entries = versions(contents, setup).filter((entry) => !NOT_A_VERSION.has(entry.value));
    if (entries.length === 0) continue;
    const rules = validateRegistryV2(await loadDataFile(setup.registry)).rules.filter(
      (rule) => rule.purl === setup.purl && !rule.usage,
    );
    for (const entry of entries) {
      const { finding, reason } = judgeRuntimeVersion(setup, entry, path, rules);
      if (finding && !seen.has(finding.id)) {
        seen.add(finding.id);
        findings.push(finding);
      }
      if (reason)
        unclassified.push({
          component: setup.component,
          reference: `${setup.key}: ${entry.value}`,
          reason: `${reason}${matrixNote(entry.combinations)}`,
          location: { path, line: entry.line },
        });
    }
  }
}
