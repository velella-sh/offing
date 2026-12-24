// `offing upgrade <name> <version>`: the files one direct upgrade changes. Planning writes nothing in the repository.
import { execFile } from "node:child_process";
import { lstat, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { promisify } from "node:util";

import { parse } from "jsonc-parser";
import semver from "semver";

import { checkDependency } from "../check-dependency.js";
import { parseImageReference } from "../detectors/container/parse-image.js";
import { collectLockData } from "../detectors/npm/lockfiles/index.js";
import { collectAlignments } from "../drift/command.js";
import { analyzeDrift, driftCollectors, type DriftCollector } from "../drift/index.js";
import { releaseMetadata } from "@velella/ebb/release-metadata";
import { cooldownDays, cooldownReason, lineReleaseDate } from "../cooldown.js";
import { keepVariant, published } from "../fix/dockerfile.js";
import { isUpgradeRuntime, moveRuntimePins } from "../fix/runtime-upgrade.js";
import {
  lockfileName,
  managers,
  regularFile,
  runPackageManager,
  withOverride,
  type PackageManagerRun,
} from "../fix/transitive.js";
import { OffingError } from "../offing-error.js";
import { object } from "./lock-graph.js";

export interface FileChange {
  path: string;
  before: string;
  after: string;
}

export interface UpgradePlan {
  name: string;
  version: string;
  changes: FileChange[];
  /** Places that name the target and were left alone, each with its location. */
  refusals: string[];
  /** Why the target version is a poor choice. A warning never stops the upgrade. */
  warnings: string[];
  /** Why the target passes the cooldown; absent when none is configured. */
  note?: string;
}

interface Planned {
  purl: string;
  changes: FileChange[];
  refusals: string[];
  warnings?: string[];
}

/** Names and versions reach package.json, branch names and Markdown, so both are held to a narrow alphabet. */
export const UPGRADE_NAME = /^(?:(?:npm|image):)?@?[a-z0-9][a-z0-9._/-]{0,127}$/i;
export const UPGRADE_VERSION = /^v?\d[0-9a-z.+-]{0,63}$/i;

const RUNTIME_ALIASES: Readonly<Record<string, string>> = { node: "nodejs", golang: "go" };
const DEPENDENCY_SECTIONS = ["dependencies", "devDependencies", "optionalDependencies"];
const DOTTED = /^\d+(?:\.\d+){0,2}$/;
const SIMPLE_RANGE = /^(\^|~|>=)?v?\d+(?:\.\d+){0,2}(?:-[0-9a-z.-]+)?$/i;
const DOCKERFILE = /^(?:Dockerfile|Containerfile)(?:\.[\w.-]+)?$|\.(?:Dockerfile|Containerfile)$/;
const YAML_WITH_IMAGES =
  /^\.github\/workflows\/[^/]+\.ya?ml$|(?:^|\/)(?:docker-)?compose[\w.-]*\.ya?ml$|^\.gitlab-ci\.yml$/;
const FROM_LINE = /^(\s*FROM\s+(?:--\S+\s+)*)(\S+)(.*)$/i;
const IMAGE_LINE = /^(\s*(?:-\s*)?(?:image|container)\s*:\s*["']?)([^\s#"']+)(.*)$/;
const RELEASE_TAG = /^v?\d+(?:\.\d+)*(-[\w.-]+)?$/;
const ENDED = new Set(["end-of-life", "end-of-support", "removed", "retired", "deprecated"]);

const execute = promisify(execFile);

function invalid(message: string): never {
  throw new OffingError("invalid-argument", message);
}

/** Node.js, Python and Go move the way `fix --runtime` moves them, but to the version the user named. */
async function moveLtsRuntime(root: string, collector: DriftCollector, release: string) {
  if (!DOTTED.test(release)) invalid(`Give ${collector.runtime} a release such as 24, 3.13 or 1.25.`);
  const refusals: string[] = [];
  const changes = await moveRuntimePins(root, await collector.collect(root), release, (pin, reason) =>
    refusals.push(`${pin.path}:${pin.line} (${pin.source} ${pin.raw}) was not rewritten: ${reason}`),
  );
  return { changes, refusals };
}

/** The other runtimes move with the aligners `drift --align` prints. */
async function alignRuntime(root: string, collector: DriftCollector, release: string) {
  const { files, refused } = await collectAlignments(root, await analyzeDrift(root, [collector]), release);
  const changes: FileChange[] = [];
  for (const [path, file] of files) {
    const before = await readFile(join(root, path), "utf8");
    const after = file.lines.join("\n") + (before.endsWith("\n") ? "\n" : "");
    if (after !== before) changes.push({ path, before, after });
  }
  // A floor the target already satisfies needs no edit.
  const above = (floor?: string) => semver.gt(semver.coerce(floor) ?? "0.0.0", semver.coerce(release) ?? "0.0.0");
  const refusals = refused
    .filter((pin) => pin.kind === "pin" || above(pin.release))
    .map((pin) => `${pin.path}:${pin.line} (${pin.source} ${pin.raw}) was not rewritten; change it by hand.`);
  return { changes, refusals };
}

async function planRuntime(root: string, runtime: string, version: string): Promise<Planned | undefined> {
  const collector = driftCollectors.find((candidate) => candidate.runtime === runtime);
  if (!collector) return undefined;
  const release = version.replace(/^v/i, "");
  const move = isUpgradeRuntime(runtime === "nodejs" ? "node" : runtime) ? moveLtsRuntime : alignRuntime;
  return { purl: `pkg:generic/${runtime}`, ...(await move(root, collector, release)) };
}

async function readManifest(root: string): Promise<string | undefined> {
  const file = await regularFile(root, "package.json");
  return "reason" in file ? undefined : file.text;
}

function declaredSections(manifest: string, name: string): { section: string; range: string }[] {
  const parsed = object(parse(manifest));
  return DEPENDENCY_SECTIONS.flatMap((section) => {
    const range = object(parsed[section])[name];
    return typeof range === "string" ? [{ section, range }] : [];
  });
}

interface LockRefresh {
  /** The lockfile change, absent when the repository has no lockfile. */
  change?: FileChange;
  /** Every version of the upgraded package the new lockfile holds. */
  locked: string[];
}

/**
 * Refreshes the lockfile in a temporary copy, so no repository script, hook or configuration runs. It locks the
 * exact version first, then restores the range, so a newer release inside the range is not picked instead.
 */
async function refreshLock(
  root: string,
  name: string,
  { exact, manifest }: { exact: string; manifest: string },
  run: PackageManagerRun,
): Promise<LockRefresh> {
  const lockName = await lockfileName(root);
  if (!lockName) {
    for (const other of [
      "package-lock.json",
      "yarn.lock",
      "pnpm-lock.yaml",
      "npm-shrinkwrap.json",
      "bun.lock",
      "bun.lockb",
    ])
      if (await lstat(join(root, other)).catch(() => undefined))
        invalid("The repository needs exactly one of package-lock.json, yarn.lock or pnpm-lock.yaml.");
    return { locked: [] };
  }
  const lock = await regularFile(root, lockName);
  if ("reason" in lock) invalid(lock.reason);
  const cwd = await mkdtemp(join(tmpdir(), "offing-upgrade-"));
  try {
    await writeFile(join(cwd, lockName), lock.text);
    const manager = managers[lockName];
    for (const next of [exact, manifest]) {
      const copy = JSON.stringify({ ...object(parse(next)), packageManager: undefined }, null, 2);
      await writeFile(join(cwd, "package.json"), `${copy}\n`);
      await run(manager.command, [...manager.install], cwd);
    }
    const after = await readFile(join(cwd, lockName), "utf8");
    const locked = [...((await collectLockData(cwd)).versions.get(name) ?? [])];
    return { change: { path: lockName, before: lock.text, after }, locked };
  } catch (error) {
    const detail = error instanceof Error ? error.message.trim().split("\n").slice(-3).join(" ") : String(error);
    return invalid(`The lockfile could not be refreshed, so nothing was changed: ${detail}`);
  } finally {
    await rm(cwd, { recursive: true, force: true });
  }
}

/** The manifest with the range each section declares moved to `target`, and with that exact version instead. */
function rewriteRanges(manifest: string, name: string, target: string, declared: ReturnType<typeof declaredSections>) {
  let after = manifest;
  let exact = manifest;
  for (const { section, range } of declared) {
    const simple = SIMPLE_RANGE.exec(range.replaceAll(" ", ""));
    if (!simple) invalid(`package.json declares ${name} as "${range}", which is not a simple version range.`);
    after = withOverride(after, [section], name, `${simple[1] ?? ""}${target}`);
    exact = withOverride(exact, [section], name, target);
  }
  return { after, exact };
}

async function planPackage(
  root: string,
  name: string,
  version: string,
  run: PackageManagerRun,
): Promise<Planned | undefined> {
  const manifest = await readManifest(root);
  const declared = manifest === undefined ? [] : declaredSections(manifest, name);
  if (manifest === undefined || declared.length === 0) return undefined;
  const target = semver.valid(version) ?? invalid(`Give ${name} a full version such as 5.0.0.`);
  const parsed = object(parse(manifest));
  if (parsed.workspaces !== undefined || (await lstat(join(root, "pnpm-workspace.yaml")).catch(() => undefined)))
    invalid("Package upgrades do not support workspaces yet.");
  const { after, exact } = rewriteRanges(manifest, name, target, declared);
  const purl = `pkg:npm/${name.replace(/^@/, "%40")}`;
  if (after === manifest) return { purl, changes: [], refusals: [] };
  const { change, locked } = await refreshLock(root, name, { exact, manifest: after }, run);
  const changes = [{ path: "package.json", before: manifest, after }];
  if (change && change.after !== change.before) changes.push(change);
  const refusals =
    change === undefined || locked.includes(target)
      ? []
      : [`${change.path} resolves ${name} to ${locked.join(", ") || "nothing"}, not ${target}; check it by hand.`];
  return { purl, changes, refusals };
}

function sameImage(value: string, name: string): boolean {
  const reference = parseImageReference(value);
  if (!reference) return false;
  const full = `${reference.registry}/${reference.repository}`;
  return [full, reference.repository, reference.repository.replace(/^library\//, "")].includes(name);
}

/**
 * The tag for `version` with the line's variant. When Ebb lists `version` for an official image but not with that
 * variant, such as `python:3.13-slim-buster`, the variant moves forward as `offing fix` moves it.
 */
function variantTag(reference: { registry: string; repository: string }, version: string, variant: string) {
  const tag = `${version}${variant}`;
  const { registry, repository } = reference;
  if (registry !== "docker.io" || !variant || !published(repository, version) || published(repository, tag))
    return { tag };
  return keepVariant(repository, version, variant);
}

/** One `FROM` or `image:` line with the target's tag replaced, keeping a variant suffix such as `-alpine`. */
function retag(
  line: string,
  pattern: RegExp,
  name: string,
  version: string,
): { line: string; change?: string } | { reason: string } | undefined {
  const match = pattern.exec(line);
  const [, prefix = "", value = "", suffix = ""] = match ?? [];
  if (!match || !sameImage(value, name)) return undefined;
  const reference = parseImageReference(value);
  const tag = reference?.tag;
  const variant = tag === undefined ? null : RELEASE_TAG.exec(tag);
  if (!reference || !tag || !variant || reference.digest !== undefined)
    return { reason: `names ${name} without a plain version tag; change it by hand.` };
  const next = version.includes("-") ? { tag: version } : variantTag(reference, version, variant[1] ?? "");
  if ("reason" in next) return { reason: `was not rewritten: ${next.reason}` };
  return { ...next, line: `${prefix}${value.slice(0, -tag.length)}${next.tag}${suffix}` };
}

async function planImage(root: string, name: string, version: string): Promise<Planned | undefined> {
  const { stdout } = await execute("git", ["ls-files", "-z"], { cwd: root, maxBuffer: 64 * 1024 * 1024 }).catch(() =>
    invalid("Image upgrades need a git repository."),
  );
  const changes: FileChange[] = [];
  const refusals: string[] = [];
  const warnings: string[] = [];
  let found = false;
  for (const path of stdout.split("\0").sort()) {
    const pattern = DOCKERFILE.test(basename(path)) ? FROM_LINE : YAML_WITH_IMAGES.test(path) ? IMAGE_LINE : undefined;
    if (!pattern || !(await lstat(join(root, path)).catch(() => undefined))?.isFile()) continue;
    const before = await readFile(join(root, path), "utf8");
    const lines = before.split("\n").map((line, index) => {
      const next = retag(line.replace(/\r$/, ""), pattern, name, version);
      if (next === undefined) return line;
      found = true;
      if ("reason" in next) {
        refusals.push(`${path}:${index + 1} ${next.reason}`);
        return line;
      }
      if (next.change)
        warnings.push(`${path}:${index + 1} moves the base image from ${next.change}. Build the image before merging.`);
      return next.line + (line.endsWith("\r") ? "\r" : "");
    });
    const after = lines.join("\n");
    if (after !== before) changes.push({ path, before, after });
  }
  const repository = name.includes("/") ? name : `library/${name}`;
  return found ? { purl: `pkg:docker/${repository}`, changes, refusals, warnings } : undefined;
}

/** A runtime id wins; otherwise the name must be a declared npm package or a used image, but not both. */
async function planTarget(root: string, name: string, version: string, run: PackageManagerRun): Promise<Planned> {
  const [, kind, bare = ""] = /^(?:(npm|image):)?(.*)$/i.exec(name) ?? [];
  if (kind === undefined) {
    const runtime = await planRuntime(root, RUNTIME_ALIASES[bare.toLowerCase()] ?? bare.toLowerCase(), version);
    if (runtime) return runtime;
  }
  const manifest = await readManifest(root);
  const isPackage = manifest !== undefined && declaredSections(manifest, bare).length > 0;
  const image = kind?.toLowerCase() === "npm" ? undefined : await planImage(root, bare, version);
  if (isPackage && image && kind === undefined)
    invalid(`${bare} is both an npm package and an image here. Say npm:${bare} or image:${bare}.`);
  const planned = image ?? (await planPackage(root, bare, version, run));
  return planned ?? invalid(`Nothing here is a runtime, image or direct npm package named ${bare}.`);
}

async function lifecycleWarnings(purl: string, version: string, today: string): Promise<string[]> {
  const check = await checkDependency({ purl, version: version.replace(/^v/i, "") });
  if (check.status !== "affected") return [];
  return check.findings
    .filter(({ event, deadline }) => ENDED.has(event) || (deadline !== undefined && deadline <= today))
    .map(({ title }) => title);
}

/** When Ebb dates the target: a runtime release line, or a version of a declared npm package it covers. */
async function targetReleaseDate(root: string, name: string, version: string, today: string) {
  const [, kind, bare = ""] = /^(?:(npm|image):)?(.*)$/i.exec(name) ?? [];
  const runtime = RUNTIME_ALIASES[bare.toLowerCase()] ?? bare.toLowerCase();
  if (kind === undefined && driftCollectors.some((collector) => collector.runtime === runtime))
    return lineReleaseDate(runtime, version, today);
  const manifest = await readManifest(root);
  if (kind?.toLowerCase() === "image" || manifest === undefined || declaredSections(manifest, bare).length === 0)
    return undefined;
  const release = releaseMetadata(`pkg:npm/${bare.replace(/^@/, "%40")}`, version.replace(/^v/i, ""), { asOf: today });
  return release.status === "known" ? release.releasedAt : undefined;
}

export async function planUpgrade(
  root: string,
  name: string,
  version: string,
  run: PackageManagerRun = runPackageManager,
  today: string = new Date().toISOString().slice(0, 10),
): Promise<UpgradePlan> {
  if (!UPGRADE_NAME.test(name) || name.includes("..")) invalid("That is not a runtime, image or package name.");
  if (!UPGRADE_VERSION.test(version)) invalid("That is not a version such as 22, 3.13 or 5.0.0.");
  // Decided before planning, so a held target never reaches a package manager or the network.
  const days = await cooldownDays(root);
  const released = days === 0 ? undefined : await targetReleaseDate(root, name, version, today);
  const held = cooldownReason(`${name} ${version}`, released, today, days);
  if (held !== undefined) return { name, version, changes: [], refusals: [held], warnings: [] };
  const { purl, changes, refusals, warnings: moved = [] } = await planTarget(root, name, version, run);
  const warnings = [...moved, ...(await lifecycleWarnings(purl, version, today))];
  changes.sort((a, b) => a.path.localeCompare(b.path));
  const why = `${name} ${version} was released on ${released}, so it passes the ${days}-day cooldown.`;
  return { name, version, changes, refusals, warnings, ...(days === 0 ? {} : { note: why }) };
}
