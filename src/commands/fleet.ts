import { readFile } from "node:fs/promises";
import process from "node:process";
import { parseArgs } from "node:util";

import { severityValues } from "../domain.js";
import { scanFleet, type FleetOptions } from "../fleet/index.js";
import { FleetHostError } from "../fleet/host.js";
import { parseFleetPins } from "../fleet/pins.js";
import { fleetHostFor, githubFleetHost, githubFleetToken, validRepositoryPath } from "../fleet/remote.js";
import { renderRollupHtml, renderRollupText } from "../rollup.js";
import type { CliCommand, CommandContext } from "./types.js";

import { simulationTargets } from "../what-if/target.js";
import { OffingError } from "../offing-error.js";
import { t } from "../i18n.js";

const options = {
  include: { type: "string", multiple: true },
  exclude: { type: "string", multiple: true },
  topic: { type: "string", multiple: true },
  repos: { type: "string" },
  jobs: { type: "string" },
  policy: { type: "string" },
  gitlab: { type: "boolean" },
  "gitlab-url": { type: "string" },
  "include-forks": { type: "boolean" },
  "include-archived": { type: "boolean" },
  json: { type: "boolean" },
  "image-lineage": { type: "boolean" },
  html: { type: "boolean" },
  format: { type: "string" },
  "no-cache": { type: "boolean" },
  "fail-on": { type: "string" },
  progress: { type: "boolean" },
  "forecast-input": { type: "boolean" },
  "campaign-input": { type: "boolean" },
  "what-if-target": { type: "string", multiple: true },
  "as-of": { type: "string" },
  actions: { type: "boolean" },
  pr: { type: "boolean" },
  "adoption-plan": { type: "boolean" },
  "rollout-template": { type: "string" },
  "rollout-pilot": { type: "string" },
  "rollout-wave": { type: "string" },
  "rollout-max-failures": { type: "string" },
  "rollout-checkouts": { type: "string" },
  "rollout-apply": { type: "string" },
  "rollout-rollback": { type: "string" },
  "rollout-journal": { type: "string" },
} as const;

async function repositoryList(file: string): Promise<string[]> {
  const source = await readFile(file, "utf8").catch(() => {
    throw new FleetHostError(t("Could not read --repos file."));
  });
  return source
    .split(/\r?\n/u)
    .map((line) => line.trim())
    .filter((line) => line && !line.startsWith("#"));
}

const parseFleetArgs = (args: string[]) => parseArgs({ args, options, allowPositionals: true });
type Flags = ReturnType<typeof parseFleetArgs>["values"];

function renderFormat(values: Flags): string {
  const selectors = [values.json, values.html, values.format !== undefined];
  const format = values.format ?? (values.json ? "json" : values.html ? "html" : "text");
  if (selectors.filter(Boolean).length > 1 || !["text", "json", "html"].includes(format)) {
    throw new FleetHostError(t("Choose one fleet format: text, json, or html."));
  }
  if (values["image-lineage"] && format !== "json")
    throw new FleetHostError(t("--image-lineage requires JSON output."));
  return format;
}

function evidenceScanOptions(values: Flags) {
  return {
    campaign: values["campaign-input"] ?? false,
    ...(values["what-if-target"]
      ? {
          whatIf: {
            targets: simulationTargets(values["what-if-target"]),
            ...(values["as-of"] === undefined ? {} : { asOf: values["as-of"] }),
          },
        }
      : {}),
    ...(values["forecast-input"] || values["campaign-input"]
      ? {
          forecast: {
            gitlab: Boolean(values.gitlab || values["gitlab-url"]),
            ...(values["as-of"] === undefined ? {} : { asOf: values["as-of"] }),
          },
        }
      : {}),
  };
}

async function selectRepositories(
  file: string | undefined,
  pinned: boolean,
): Promise<Pick<FleetOptions, "pins" | "repositories">> {
  if (file === undefined) return {};
  const lines = await repositoryList(file);
  if (pinned) return { pins: parseFleetPins(lines) };
  if (!lines.every(validRepositoryPath)) {
    throw new FleetHostError(t("The --repos file must contain one repository name per line."));
  }
  return { repositories: lines };
}

async function scanOptions(values: Flags, pinned: boolean): Promise<FleetOptions> {
  return {
    jobs: Number(values.jobs ?? "4"),
    imageLineage: values["image-lineage"] ?? false,
    noCache: values["no-cache"] ?? false,
    include: values.include ?? [],
    exclude: values.exclude ?? [],
    topics: values.topic ?? [],
    includeForks: values["include-forks"] ?? false,
    includeArchived: values["include-archived"] ?? false,
    ...(values.policy ? { policy: values.policy } : {}),
    ...(await selectRepositories(values.repos, pinned)),
    ...(values.progress ? { onProgress: ({ name, status }) => process.stderr.write(`${name}: ${status}\n`) } : {}),
    ...evidenceScanOptions(values),
  };
}

function severityIndex(threshold: string): number {
  const index = severityValues.findIndex((value) => value === threshold);
  if (index < 0 && threshold !== "none") throw new FleetHostError(t("Unknown fleet severity threshold."));
  return index;
}

function validateEvidenceFlags(values: Flags, format: string): void {
  if (values["forecast-input"] && format !== "json")
    throw new FleetHostError(t("{flag} requires JSON output.", { flag: "--forecast-input" }));
  if (values["what-if-target"] && format !== "json")
    throw new FleetHostError(t("{flag} requires JSON output.", { flag: "--what-if-target" }));
  if (values["campaign-input"] && format !== "json")
    throw new FleetHostError(t("{flag} requires JSON output.", { flag: "--campaign-input" }));
  if (
    values["as-of"] !== undefined &&
    !values["forecast-input"] &&
    !values["what-if-target"] &&
    !values["campaign-input"]
  ) {
    throw new FleetHostError(t("--as-of on fleet requires --forecast-input, --campaign-input, or --what-if-target."));
  }
}

function fleetInvocation(positionals: string[], values: Flags) {
  if (positionals.length === 0 && values.repos !== undefined && !values.gitlab && !values["gitlab-url"]) {
    return { namespace: "", pinned: true };
  }
  const [namespace] = positionals;
  if (positionals.length !== 1 || !namespace || !validRepositoryPath(namespace)) return undefined;
  return { namespace, pinned: false };
}

/** `--actions --pr` writes: one rescue pull request per repository, unlike every other fleet run. */
async function rescue(namespace: string, values: Flags, ctx: CommandContext): Promise<number> {
  if (!values.actions || !values.pr || values.gitlab || values["gitlab-url"] || !namespace) {
    return ctx.fail("usage", t("Usage: offing fleet <organization> --actions --pr (GitHub only)"));
  }
  const token = await githubFleetToken();
  if (!token) return ctx.fail("usage", t("Set GITHUB_TOKEN or GH_TOKEN, or run gh auth login."));
  const { describeRescue, rescueOrganization } = await import("../actions-rescue.js");
  const selection = await selectRepositories(values.repos, false);
  const { results, failures } = await rescueOrganization(
    namespace,
    { token },
    {
      ...(selection.repositories ? { repositories: selection.repositories } : {}),
      include: values.include ?? [],
      exclude: values.exclude ?? [],
      includeForks: values["include-forks"] ?? false,
    },
  );
  for (const result of results) process.stdout.write(`${describeRescue(result)}\n`);
  for (const { repository, reason } of failures)
    process.stderr.write(`${t("{repository}: failed: {reason}", { repository, reason })}\n`);
  return failures.length > 0 ? 1 : 0;
}

const planFlags = new Set([
  "adoption-plan",
  "json",
  "format",
  "repos",
  "jobs",
  "include",
  "exclude",
  "topic",
  "include-forks",
  "include-archived",
  "rollout-template",
  "rollout-pilot",
  "rollout-wave",
  "rollout-max-failures",
  "rollout-checkouts",
]);

async function runAdoption(selected: { namespace: string; pinned: boolean }, values: Flags) {
  if (renderFormat(values) !== "json" || Object.keys(values).some((name) => !planFlags.has(name))) {
    throw new FleetHostError(t("--adoption-plan requires GitHub inputs and JSON output."));
  }
  const { planFleetAdoption } = await import("./internal/fleet-adoption.js");
  const host = githubFleetHost(values["rollout-checkouts"] ? undefined : await githubFleetToken());
  return planFleetAdoption(host, selected.namespace, await scanOptions(values, selected.pinned), {
    checkouts: values["rollout-checkouts"],
    pilot: values["rollout-pilot"],
    wave: values["rollout-wave"],
    failures: values["rollout-max-failures"],
    template: values["rollout-template"],
  });
}

function mutationRequested(args: string[]): boolean {
  return args.some((argument) => /^--rollout-(?:apply|rollback)(?:=|$)/u.test(argument));
}

async function run(args: string[], ctx: CommandContext): Promise<number> {
  try {
    if (mutationRequested(args)) {
      const { runFleetRollout } = await import("./internal/fleet-adoption.js");
      return await runFleetRollout(args, ctx);
    }
    const { values, positionals } = parseFleetArgs(args);
    const selected = fleetInvocation(positionals, values);
    if (!selected) {
      return ctx.fail(
        "usage",
        t("Usage: {command}", { command: "offing fleet <organization|group> [--gitlab] [--json | --html]" }),
      );
    }
    if (values["adoption-plan"]) return await runAdoption(selected, values);
    if (Object.keys(values).some((name) => name.startsWith("rollout-"))) {
      return ctx.fail("usage", t("Rollout options require --adoption-plan, --rollout-apply, or --rollout-rollback."));
    }
    if (values.actions || values.pr) return await rescue(selected.namespace, values, ctx);
    const format = renderFormat(values);
    const index = severityIndex(values["fail-on"] ?? "none");
    validateEvidenceFlags(values, format);
    const { namespace, pinned } = selected;
    const host = pinned ? githubFleetHost() : await fleetHostFor(values.gitlab, values["gitlab-url"]);
    const result = await scanFleet(host, namespace, await scanOptions(values, pinned));
    const output =
      format === "json"
        ? JSON.stringify(result, null, 2)
        : format === "html"
          ? renderRollupHtml(result)
          : renderRollupText(result);
    process.stdout.write(`${output}\n`);
    const policyFailed = result.repositoryStatus.some(
      ({ compliance }) => compliance && compliance.status !== "compliant",
    );
    const gateFailed = index >= 0 && severityValues.slice(index).some((severity) => result.severities[severity] > 0);
    return policyFailed || gateFailed ? 1 : 0;
  } catch (error) {
    return fleetError(error, ctx);
  }
}

function fleetError(error: unknown, ctx: CommandContext): number {
  if (error instanceof FleetHostError || (error instanceof OffingError && error.code === "invalid-argument"))
    return ctx.fail("usage", error.message);
  if (
    error instanceof TypeError &&
    "code" in error &&
    typeof error.code === "string" &&
    error.code.startsWith("ERR_PARSE_ARGS")
  ) {
    return ctx.fail("usage", t("Unknown fleet option or missing option value."));
  }
  throw error;
}

export const command: CliCommand = {
  name: "fleet",
  flags: Object.keys(options).map((key) => `--${key}`),
  example: "offing fleet my-organization --json --jobs 4",
  usage: [
    "  offing fleet <organization> --adoption-plan --json [--rollout-template <workflow@SHA>] [--rollout-pilot <n>] [--rollout-wave <n>] [--rollout-max-failures <n>]   # plan a staged CI rollout",
    "  offing fleet --repos <pins-file> --adoption-plan --json [--rollout-checkouts <map.json>]",
    "  offing fleet --rollout-apply <plan.json> --rollout-checkouts <map.json> --rollout-journal <journal.json>",
    "  offing fleet --rollout-rollback <plan.json> --rollout-checkouts <map.json> --rollout-journal <journal.json>",
    "  offing fleet <organization|group> --policy <file|reference> [--json | --html]",
    "  offing fleet <organization|group> [--gitlab] [--gitlab-url <url>] [--json | --html]   # scan pinned repository inputs",
    "  offing fleet <organization|group> [--include <glob>] [--exclude <glob>] [--topic <topic>] [--repos <file>] [--image-lineage --json]",
    "  offing fleet <organization> --actions --pr [--include <glob>] [--exclude <glob>] [--repos <file>]   # one workflow rescue pull request per repository",
    "  offing fleet --repos <file> [--json | --html]   # read public github/owner/repository@SHA pins across owners",
    "  offing fleet <organization|group> --json --forecast-input [--as-of <YYYY-MM-DD>]   # save private forecast evidence",
    "  offing fleet <organization|group> --json --campaign-input [--as-of <YYYY-MM-DD>]   # save private planning evidence",
    "  offing fleet <organization|group> --json --what-if-target <runtime@version> [--as-of <YYYY-MM-DD>]",
  ],
  run,
};
