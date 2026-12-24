import { readFile, readdir } from "node:fs/promises";
import { basename, join } from "node:path";

import { loadDataFile } from "../../ebb-data.js";
import { relativePosix } from "../../paths.js";
import { validateRegistryV2 } from "@velella/ebb/registry";
import type { RegistryV2Rule } from "@velella/ebb/registry";
import { DETECTOR_API_VERSION } from "../../sdk.js";
import type {
  Detector,
  DetectorAnalysis,
  DetectorContext,
  DetectorFinding,
  DetectorInputs,
  DetectorUnclassifiedReference,
} from "../../sdk.js";
import { versContains } from "@velella/ebb/vers/index";
import { parseCode } from "./parse-code.js";
import { parseAppYaml, parseServerlessYml } from "./parse-serverless-yml.js";
import type { RuntimeDeclaration } from "./parse-serverless-yml.js";
import { parseTemplate } from "./parse-template.js";
import { parseTf } from "./parse-tf.js";

/**
 * Serverless runtime lifecycle detector.
 *
 * It reads AWS SAM / CloudFormation `template.yaml` / `template.yml`, Serverless Framework
 * `serverless.yml`, App Engine `app.yaml`, Terraform `*.tf` files, `serverless.ts`, and AWS CDK and Pulumi
 * programs (parsed, never executed), and matches each literal runtime identifier against
 * the rules whose Package URL embeds that identifier (`pkg:generic/aws-lambda-runtime/<id>`,
 * `pkg:generic/google-cloud-functions-runtime/<id>`, or `pkg:generic/azure-app-service/<stack>` for
 * Azure `application_stack` version pins). The first rule whose VERS range contains the identifier
 * (or the Azure version pin) wins. A rule whose VERS is malformed is skipped so it cannot hide a
 * later rule. Cloud tools are never run and nothing is fetched.
 */

const MAXIMUM_DEPTH = 8;
const MAXIMUM_FILES = 500;
// shortcut: source files past this are not read; raise it when a larger CDK or Pulumi monorepo needs it.
const MAXIMUM_CODE_FILES = 2000;
const SKIPPED_DIRECTORIES = new Set([
  ".git",
  "node_modules",
  "vendor",
  "dist",
  "build",
  "target",
  ".venv",
  "venv",
  "fixtures",
  "__fixtures__",
  "testdata",
  "cdk.out",
]);
const CODE_FILE = /(?<!\.d)\.(?:[cm]?[jt]s|py)$/;
const TEMPLATE_NAMES = new Set(["template.yaml", "template.yml"]);
const SERVERLESS_YML = "serverless.yml";
const AWS_PURL_PREFIX = "pkg:generic/aws-lambda-runtime/";
const GCLOUD_PURL_PREFIX = "pkg:generic/google-cloud-functions-runtime/";
const APP_ENGINE_PURL_PREFIX = "pkg:generic/google-appengine-runtime/";
const AZURE_APP_SERVICE_PURL_PREFIX = "pkg:generic/azure-app-service/";

type ServerlessFileKind = "template" | "serverless-yml" | "tf" | "app-yaml" | "code";

interface ServerlessFile {
  path: string;
  kind: ServerlessFileKind;
}

function kindOf(name: string): ServerlessFileKind | undefined {
  if (TEMPLATE_NAMES.has(name)) return "template";
  if (name === SERVERLESS_YML) return "serverless-yml";
  if (name === "app.yaml") return "app-yaml";
  if (name.endsWith(".tf")) return "tf";
  return CODE_FILE.test(name) ? "code" : undefined;
}

async function serverlessFiles(root: string): Promise<ServerlessFile[]> {
  const files: ServerlessFile[] = [];
  // Source files are far more numerous than declaration files, so each has its own limit.
  const room = { code: MAXIMUM_CODE_FILES, other: MAXIMUM_FILES };
  async function walk(directory: string, depth: number): Promise<void> {
    if (depth > MAXIMUM_DEPTH) return;
    let entries;
    try {
      entries = await readdir(directory, { withFileTypes: true });
    } catch {
      return;
    }
    for (const entry of entries.sort((left, right) => left.name.localeCompare(right.name))) {
      if (entry.isSymbolicLink()) continue;
      if (entry.isDirectory()) {
        if (!SKIPPED_DIRECTORIES.has(entry.name)) await walk(join(directory, entry.name), depth + 1);
        continue;
      }
      const kind = entry.isFile() ? kindOf(entry.name.toLowerCase()) : undefined;
      if (kind && room[kind === "code" ? "code" : "other"]-- > 0)
        files.push({ path: join(directory, entry.name), kind });
    }
  }
  await walk(root, 0);
  return files;
}

async function parseFile(
  kind: ServerlessFileKind,
  path: string,
  contents: string,
): Promise<{ declarations: RuntimeDeclaration[]; unknown: Array<{ reference: string; line: number }> }> {
  if (kind === "code") return parseCode(basename(path), contents);
  const parsers = {
    template: parseTemplate,
    "serverless-yml": parseServerlessYml,
    "app-yaml": parseAppYaml,
    tf: parseTf,
  };
  return { declarations: parsers[kind](contents), unknown: [] };
}

/** Candidate Package URLs for a runtime identifier as written in the declaration; a known platform or Azure stack narrows them. */
export function candidatePurls(
  identifier: string,
  platform?: RuntimeDeclaration["platform"],
  stack?: RuntimeDeclaration["stack"],
): string[] {
  if (stack) return [`${AZURE_APP_SERVICE_PURL_PREFIX}${stack}`];
  const aws = `${AWS_PURL_PREFIX}${identifier}`;
  const gcp = `${GCLOUD_PURL_PREFIX}${identifier}`;
  if (platform === "gae") return [`${APP_ENGINE_PURL_PREFIX}${identifier}`];
  return platform === "aws" ? [aws] : platform === "gcp" ? [gcp] : [aws, gcp];
}

/** The first rule whose VERS range contains the version. A rule that cannot be compared is skipped. */
function firstMatchingRule(rules: readonly RegistryV2Rule[], version: string): RegistryV2Rule | undefined {
  for (const rule of rules) {
    try {
      if (versContains(rule.vers, version)) return rule;
    } catch {
      continue;
    }
  }
  return undefined;
}

function rulesByPurl(rules: readonly RegistryV2Rule[]): Map<string, RegistryV2Rule[]> {
  const grouped = new Map<string, RegistryV2Rule[]>();
  for (const rule of rules) {
    const existing = grouped.get(rule.purl);
    if (existing) existing.push(rule);
    else grouped.set(rule.purl, [rule]);
  }
  return grouped;
}

/** The finding for one declared runtime, or undefined when no rule covers it. */
function findingFor(
  byPurl: Map<string, RegistryV2Rule[]>,
  path: string,
  { value, line, platform, stack }: RuntimeDeclaration,
): DetectorFinding | undefined {
  for (const purl of candidatePurls(value, platform, stack)) {
    const rule = firstMatchingRule(byPurl.get(purl) ?? [], value);
    if (!rule) continue;
    return {
      id: `${rule.id}:${path}:${line}`,
      ruleId: rule.id,
      title: rule.title,
      summary: `${path} declares runtime ${value}. ${rule.summary}`,
      severity: rule.severity,
      location: { path, line },
      ...(rule.replacement ? { replacement: rule.replacement } : {}),
      ...(rule.deadline ? { deadline: rule.deadline } : {}),
      ...(rule.migration ? { migration: rule.migration } : {}),
      sources: rule.sources,
    };
  }
  return undefined;
}

export class ServerlessDetector implements Detector {
  readonly apiVersion = DETECTOR_API_VERSION;
  readonly id = "serverless";
  /** The files `scan` may read; conformance fails a scan that reads another. */
  readonly inputs: DetectorInputs = {
    fileNames: ["template.yaml", "template.yml", "serverless.yml", "app.yaml"],
    extensions: [".tf", ".ts", ".js", ".mts", ".cts", ".mjs", ".cjs", ".py"],
  };

  constructor(
    private readonly loadRules: () => Promise<RegistryV2Rule[]> = async () =>
      validateRegistryV2(await loadDataFile("registry/serverless.json")).rules,
  ) {}

  async scan(context: DetectorContext): Promise<DetectorFinding[]> {
    return [...(await this.analyze(context)).findings];
  }

  async analyze(context: DetectorContext): Promise<DetectorAnalysis> {
    const files = await serverlessFiles(context.root);
    if (files.length === 0) return { findings: [], unclassified: [] };

    const byPurl = rulesByPurl(await this.loadRules());
    const findings: DetectorFinding[] = [];
    const unclassified: DetectorUnclassifiedReference[] = [];

    for (const file of files) {
      let contents: string;
      try {
        contents = await readFile(file.path, "utf8");
      } catch {
        continue;
      }
      const path = relativePosix(context.root, file.path);
      const { declarations, unknown } = await parseFile(file.kind, file.path, contents);
      for (const { reference, line } of unknown) {
        unclassified.push({
          component: "serverless-runtime",
          reference,
          reason: "the runtime is computed and Offing does not execute code, so it is unknown",
          location: { path, line },
        });
      }
      for (const declaration of declarations) {
        const finding = findingFor(byPurl, path, declaration);
        if (finding) findings.push(finding);
      }
    }

    findings.sort(
      (left, right) =>
        left.location.path.localeCompare(right.location.path) ||
        (left.location.line ?? 0) - (right.location.line ?? 0) ||
        left.id.localeCompare(right.id),
    );
    return { findings, unclassified };
  }
}

export const serverlessDetector = new ServerlessDetector();
