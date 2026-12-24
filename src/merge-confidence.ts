/**
 * The confidence signals of a fix pull request: age and adoption of each target version from Ebb's bundled release
 * table, and the success rate of each migration in published receipts. Never uses the network.
 * The format is docs/spec/merge-confidence/v1.md.
 */
import { readFile } from "node:fs/promises";
import { basename, resolve } from "node:path";

import ebbPackage from "@velella/ebb/package.json" with { type: "json" };
import { formatPurl } from "@velella/ebb/purl";
import { releaseMetadata, type ReleaseMetadataResult } from "@velella/ebb/release-metadata";
import semver from "semver";

import { record } from "./agent-drivers/result.js";
import type { FilePatch } from "./fix/index.js";
import { PUBLIC_RECEIPTS, type PublicReceipt } from "./public-receipts.js";
import type { Receipt } from "./receipt.js";
import { isGitCommit, VERIFY_RESULT_SCHEMA } from "./verify-result.js";
import { VERSION } from "./version.js";

export const MERGE_CONFIDENCE_SCHEMA = "offing.merge-confidence.v1" as const;
export const MERGE_CONFIDENCE_ARTIFACT = "offing-merge-confidence.json";
export const MERGE_CONFIDENCE_MARKER = "<!-- offing-merge-confidence:v1 -->";
/** Below this many public receipts a success rate says nothing, so none is given. */
const MINIMUM_RECEIPTS = 5;
const ROWS = 20;
const INLINE_BYTES = 12 * 1024;

export interface TargetVersion {
  type: "npm" | "pypi";
  name: string;
  version: string;
}

type KnownRelease = Extract<ReleaseMetadataResult, { status: "known" }>;

export type VersionSignal = { purl: string; version: string; record: string } & (
  | { status: "unknown" }
  | ({ status: "known" } & Pick<KnownRelease, "releasedAt" | "ageDays" | "source" | "usage">)
);

export interface MigrationSignal {
  rule: string;
  passed: number;
  total: number;
  minimum: number;
  status: "measured" | "not-enough-data";
  rate: number | null;
  receipts: string[];
}

export interface MergeConfidence {
  schemaVersion: typeof MERGE_CONFIDENCE_SCHEMA;
  asOf: string;
  versions: VersionSignal[];
  migrations: MigrationSignal[];
  receiptIndex: string;
}

type Declared = Omit<TargetVersion, "version"> & { spec: string };

const NPM_LINE = /^\s*"([^"]+)"\s*:\s*"([^"]+)"/;
const PYTHON_LINE = /^\s*["']?([A-Za-z0-9][A-Za-z0-9._-]*)(?:\[[^\]]*\])?\s*(?:==|>=)\s*([0-9][^\s;,"'#]*)/;
const DEPENDENCY_SECTIONS = ["dependencies", "devDependencies", "peerDependencies", "optionalDependencies"];

function declared(path: string, line: string): Declared | undefined {
  const name = basename(path);
  const npm = name === "package.json";
  if (!npm && name !== "pyproject.toml" && !/^requirements.*\.txt$/i.test(name)) return undefined;
  const match = (npm ? NPM_LINE : PYTHON_LINE).exec(line);
  if (!match?.[1] || !match[2]) return undefined;
  return { type: npm ? "npm" : "pypi", name: match[1], spec: match[2] };
}

/** The lines a patch adds as dependency declarations, without those it merely moves. */
function addedDeclarations({ path, diff }: FilePatch): Declared[] {
  const lines = diff.split("\n").filter((line) => !/^(\+\+\+|---) /.test(line));
  const read = (sign: string) =>
    lines.filter((line) => line.startsWith(sign)).flatMap((line) => declared(path, line.slice(1)) ?? []);
  const key = (entry: Declared) => `${entry.name}\n${entry.spec}`;
  const removed = new Set(read("-").map(key));
  return read("+").filter((entry) => !removed.has(key(entry)));
}

/** A `package.json` line is a dependency only when a dependency section of the patched file holds it. */
async function npmDependencies(root: string, path: string): Promise<Set<string>> {
  const manifest = record(JSON.parse(await readFile(resolve(root, path), "utf8")));
  return new Set(DEPENDENCY_SECTIONS.flatMap((section) => Object.keys(record(manifest?.[section]) ?? {})));
}

/** The npm and PyPI versions the patched manifests under `root` now ask for; a range counts as its minimum. */
export async function targetVersions(root: string, patches: readonly FilePatch[]): Promise<TargetVersion[]> {
  const found = new Map<string, TargetVersion>();
  for (const patch of patches) {
    let entries = addedDeclarations(patch);
    if (entries.some(({ type }) => type === "npm")) {
      const names = await npmDependencies(root, patch.path);
      entries = entries.filter(({ name }) => names.has(name));
    }
    for (const { type, name, spec } of entries) {
      const version = type === "pypi" ? spec : semver.validRange(spec) && semver.minVersion(spec)?.version;
      if (version) found.set(`${type}\n${name}\n${version}`, { type, name, version });
    }
  }
  return [...found.keys()].sort().flatMap((key) => found.get(key) ?? []);
}

function purlOf({ type, name }: TargetVersion): string {
  if (type === "pypi") return formatPurl({ type, name: name.toLowerCase().replace(/[-_.]+/g, "-") });
  const slash = name.indexOf("/");
  return formatPurl(
    slash < 0 ? { type, name } : { type, namespace: name.slice(0, slash), name: name.slice(slash + 1) },
  );
}

function versionSignal(target: TargetVersion, asOf: string): VersionSignal {
  const purl = purlOf(target);
  const record = `https://unpkg.com/@velella/ebb@${ebbPackage.version}/registry/tables/release-metadata.json`;
  const base = { purl, version: target.version, record };
  const release = releaseMetadata(purl, target.version, { asOf });
  if (release.status === "unknown") return { ...base, status: "unknown" };
  const { releasedAt, ageDays, source, usage } = release;
  // npm's "last-week" address moves on; the period's own address keeps answering with this count.
  if (!usage) return { ...base, status: "known", releasedAt, ageDays, source };
  const url = usage.source.url.replace("/point/last-week/", `/point/${usage.period.start}:${usage.period.end}/`);
  const pinned = { ...usage, source: { ...usage.source, url } };
  return { ...base, status: "known", releasedAt, ageDays, source, usage: pinned };
}

/** A receipt counts only when anyone can open it and it names the two commits it compared. */
function countable({ url, result }: PublicReceipt): boolean {
  return (
    url.startsWith("https://") &&
    result.schemaVersion === VERIFY_RESULT_SCHEMA &&
    isGitCommit(result.before.commit) &&
    isGitCommit(result.after.commit) &&
    (["resolved", "remaining", "introduced"] as const).every((key) => result.counts[key] === result[key].length)
  );
}

export function migrationSignal(rule: string, receipts: readonly PublicReceipt[]): MigrationSignal {
  const attempted = new Map<string, PublicReceipt>();
  for (const receipt of receipts.filter(countable)) {
    const { before, after, resolved, remaining } = receipt.result;
    if ([...resolved, ...remaining].some((finding) => finding.rule === rule)) {
      attempted.set(`${before.commit}..${after.commit}`, receipt);
    }
  }
  const all = [...attempted.values()];
  const passed = all.filter(
    ({ result }) => !result.remaining.some((finding) => finding.rule === rule) && result.introduced.length === 0,
  ).length;
  const measured = all.length >= MINIMUM_RECEIPTS;
  return {
    rule,
    passed,
    total: all.length,
    minimum: MINIMUM_RECEIPTS,
    status: measured ? "measured" : "not-enough-data",
    rate: measured ? passed / all.length : null,
    receipts: all.map(({ url }) => url).sort(),
  };
}

export function buildMergeConfidence(input: {
  asOf: string;
  targets: readonly TargetVersion[];
  receipt: Receipt;
  receipts?: readonly PublicReceipt[];
}): MergeConfidence {
  const rules = [...new Set(input.receipt.resolved.map(({ rule }) => rule))].sort();
  return {
    schemaVersion: MERGE_CONFIDENCE_SCHEMA,
    asOf: input.asOf,
    versions: input.targets.map((target) => versionSignal(target, input.asOf)),
    migrations: rules.map((rule) => migrationSignal(rule, input.receipts ?? PUBLIC_RECEIPTS)),
    receiptIndex: `https://github.com/velella-sh/offing/blob/v${VERSION}/src/public-receipts.ts`,
  };
}

const escape = (value: string) => value.replace(/[\r\n]+/g, " ").replace(/[\\|`<>[\]*_]/g, "\\$&");

function versionRow(signal: VersionSignal): string {
  const name = `${escape(signal.purl)}@${escape(signal.version)}`;
  const record = `[Ebb table](${signal.record})`;
  if (signal.status === "unknown") return `| ${name} | not enough data | not enough data | ${record} |`;
  const age = signal.ageDays === null ? "not released yet" : `${signal.ageDays} days`;
  const usage = signal.usage
    ? `[${signal.usage.value} downloads](${signal.usage.source.url}), ${signal.usage.scope}, ${signal.usage.period.start} to ${signal.usage.period.end}`
    : "not enough data";
  return `| ${name} | [${age}](${signal.source.url}), released ${signal.releasedAt} | ${usage} | ${record} |`;
}

function migrationRow(signal: MigrationSignal, index: string): string {
  const links = signal.receipts.slice(0, ROWS).map((url, i) => `[${i + 1}](<${url}>)`);
  const count = `${signal.passed} of ${signal.total} [public receipts](${index})`;
  const result =
    signal.rate === null
      ? `not enough data: ${count} passed (minimum ${signal.minimum})`
      : `${Math.round(signal.rate * 100)}%: ${count} passed`;
  return `| ${escape(signal.rule)} | ${result} ${links.join(" ")} |`;
}

function table(header: string[], rows: string[]): string {
  const more = rows.length > ROWS ? `\n\n_Showing ${ROWS} of ${rows.length}. See the artifact for the rest._` : "";
  const head = [`| ${header.join(" | ")} |`, `| ${header.map(() => "---").join(" | ")} |`];
  return [...head, ...rows.slice(0, ROWS)].join("\n") + more;
}

export function renderMergeConfidence(signals: MergeConfidence): string {
  const json = "```json\n" + JSON.stringify(signals) + "\n```";
  return [
    MERGE_CONFIDENCE_MARKER,
    `## Merge confidence\n\nAs of ${signals.asOf}. These are signals for a reviewer, not a verdict. [Format](https://velella.sh/offing/spec/merge-confidence/v1/).`,
    signals.versions.length
      ? table(["Target version", "Age", "Adoption", "Record"], signals.versions.map(versionRow))
      : "This change set names no npm or PyPI target version.",
    signals.migrations.length
      ? table(
          ["Migration", "Success rate"],
          signals.migrations.map((signal) => migrationRow(signal, signals.receiptIndex)),
        )
      : "",
    Buffer.byteLength(json, "utf8") <= INLINE_BYTES
      ? `<details>\n<summary>${MERGE_CONFIDENCE_SCHEMA}</summary>\n\n${json}\n\n</details>`
      : `Artifact: \`${MERGE_CONFIDENCE_ARTIFACT}\``,
  ]
    .filter(Boolean)
    .join("\n\n");
}
