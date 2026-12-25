import { defineCodemod } from "./kit/define.js";
import { readFile } from "node:fs/promises";
import { basename, isAbsolute, relative, resolve } from "node:path";

import { applyEdits, patchFor } from "./codemods/shared/edits.js";
import { loadDataFile } from "../ebb-data.js";
import { imageLifecycle, loadImageRules } from "../detectors/container/image-lifecycle.js";
import type { ImageRules } from "../detectors/container/image-lifecycle.js";
import { parseImageReference } from "../detectors/container/parse-image.js";
import type { ImageReference } from "../detectors/container/parse-image.js";
import { undatedReason } from "../cooldown.js";
import type { Finding } from "../domain.js";
import { validateRegistryV2 } from "@velella/ebb/registry";
import { baseImageOf, codenamesOf, nextCodename } from "@velella/ebb/compat";
import { required } from "../required.js";
import type { FilePatch, Refuse } from "./types.js";

/** A job `container:` or `image:` line; the groups match those of FROM_LINE. */
const JOB_IMAGE_LINE = /^(\s*(?:-\s*)?(?:image|container)\s*:\s*["']?)([^\s#"']+)(.*)$/;
const WORKFLOW = /^\.github\/workflows\/[^/]+\.ya?ml$/i;
const DOCKERFILE = /^(?:Dockerfile|Containerfile)(?:\.[A-Za-z0-9_.-]+)?$|\.(?:Dockerfile|Containerfile)$/;
const FROM_LINE = /^(\s*FROM\s+(?:--[^\s]+\s+)*)([^\s]+)(.*)$/i;
/** A tag named in prose, such as `node:22` in "such as node:22"; URLs and digests do not carry a tag this matches. */
const NAMED_TAG = /(?<![A-Za-z0-9._/-])([a-z0-9][a-z0-9._/-]*):([A-Za-z0-9][A-Za-z0-9_.-]{0,127})(?![A-Za-z0-9_.-])/g;
const RELEASE_TAG = /^(\d+(?:\.\d+){0,2})(.*)$/;
const COMPOSE = /^(?:docker-)?compose(?:\.[A-Za-z0-9_.-]+)?\.ya?ml$/;
const YAML = /\.ya?ml$/;
const OS_REPOSITORY = /^library\/(debian|ubuntu)$/;
/** A debian or ubuntu tag: a codename or release number, optionally `-slim`. */
const OS_TAG = /^([a-z]+|\d+(?:\.\d+)?)(-slim)?$/;
const ALPINE = /^alpine(\d+)\.(\d+)$/;
/** shortcut: how far ahead a pinned Alpine minor is searched; raise it if Ebb lists releases further apart. */
const ALPINE_LOOKAHEAD = 20;
const WORKFLOW_IMAGE_RULE_PREFIXES = ["container.", "elixir.runtime.", "deno.runtime.", "deno.bun.runtime."];

interface ImageEdit {
  /** The reference the finding reported, parsed from its summary. */
  current: ImageReference;
  /** The tag to write, without the repository. */
  target: string;
  /** Why the reviewer must check the base image, when the rewrite changes its distribution release. */
  change?: string;
}

interface Targets {
  lines: Map<number, ImageEdit>;
  findings: Finding[];
}

/** The image a finding's summary reports, or undefined for a finding that does not name one (a rootfs or RUN install). */
function reportedImage(finding: Finding): ImageReference | undefined {
  const marker = " uses ";
  const start = finding.summary.indexOf(marker);
  if (start < 0) return undefined;
  const rest = finding.summary.slice(start + marker.length);
  const end = rest.indexOf(". ");
  return end < 0 ? undefined : parseImageReference(rest.slice(0, end));
}

/** The distro parts of a tag suffix, ignoring versions: `20-alpine3.19` and `22-alpine3.20` share `["alpine"]`. */
function distroFamily(tag: string): string[] | undefined {
  const suffix = RELEASE_TAG.exec(tag)?.[2];
  if (suffix === undefined) return undefined;
  return suffix
    .toLowerCase()
    .split("-")
    .filter(Boolean)
    .map((part) => part.replace(/[\d.]+$/, ""));
}

function compareVersions(left: string, right: string): number {
  const a = left.split(".").map(Number);
  const b = right.split(".").map(Number);
  for (let index = 0; index < Math.max(a.length, b.length); index += 1) {
    const difference = (a[index] ?? 0) - (b[index] ?? 0);
    if (difference !== 0) return difference;
  }
  return 0;
}

/**
 * The one tag the rule names for this image, or why there is no single safe target. A replacement that names no tag,
 * names several, or names a tag for another image is ambiguous; a tag in a different distro family would change the
 * base operating system, which the rule does not cover; and an older tag is not a repair.
 */
function rewriteTarget(replacement: string | undefined, current: ImageReference): Target {
  const named = [...(replacement ?? "").matchAll(NAMED_TAG)].flatMap((match) => {
    const parsed = parseImageReference(`${match[1]}:${match[2]}`);
    return parsed?.tag !== undefined && parsed.registry === current.registry && parsed.repository === current.repository
      ? [parsed.tag]
      : [];
  });
  const [target, ...others] = [...new Set(named)];
  if (target === undefined) {
    const distro = current.registry === "docker.io" ? OS_REPOSITORY.exec(current.repository)?.[1] : undefined;
    if (distro === "debian" || distro === "ubuntu") return nextRelease(distro, current);
    return {
      reason: "The rule's replacement does not name a tag for this image.",
    };
  }
  if (others.length > 0)
    return {
      reason: "The rule's replacement names more than one tag; the target is ambiguous.",
    };

  return releaseTarget(current, target);
}

/**
 * A rule may name a line that already has an announced end of life, which the next scan reports as a new finding. Follow
 * that line's own replacement while it names a newer tag. Rules decide, never the clock (decision 0010).
 */
function lastingTarget(current: ImageReference, first: Target, rules: ImageRules): Target {
  let target = first;
  while ("tag" in target) {
    const { rule } = imageLifecycle({ ...current, tag: target.tag }, rules);
    if (rule?.event !== "scheduled-end-of-life") break;
    const next = rewriteTarget(rule.replacement, current);
    if (!("tag" in next) || compareVersions(release(next.tag), release(target.tag)) <= 0) break;
    target = next;
  }
  return target;
}

function release(tag: string): string {
  return RELEASE_TAG.exec(tag)?.[1] ?? "";
}

/** The rule's tag applied to the current image: a newer release line that keeps the variant the image uses. */
function releaseTarget(current: ImageReference, target: string): Target {
  if (current.tag === undefined) return { reason: "The image has no tag to rewrite." };
  const currentParts = RELEASE_TAG.exec(current.tag);
  const targetParts = RELEASE_TAG.exec(target);
  if (!currentParts || !targetParts) return { reason: "The image tag does not name a release line." };
  const currentFamily = distroFamily(current.tag);
  const targetFamily = distroFamily(target);
  const keepsVariant = targetParts[2] === "" && currentParts[2] !== "" && current.registry === "docker.io";
  if (!keepsVariant && currentFamily?.join("-") !== targetFamily?.join("-")) {
    return {
      reason: `The rule's replacement tag "${target}" is not in the same distro family as "${current.tag}".`,
    };
  }
  const currentVersion = currentParts[1];
  const targetVersion = targetParts[1];
  if (currentVersion === undefined || targetVersion === undefined)
    return { reason: "The image tag does not name a release line." };
  if (compareVersions(targetVersion, currentVersion) <= 0) {
    return {
      reason: `The rule's replacement tag "${target}" is not newer than the current tag "${current.tag}".`,
    };
  }
  return keepsVariant ? keepVariant(current.repository, targetVersion, currentParts[2] ?? "") : { tag: target };
}

type Target = { tag: string; change?: string } | { reason: string };

/** `debian:bullseye-slim` names its release, so the rule's repair is the vendor's next release in the same form. */
function nextRelease(distro: "debian" | "ubuntu", current: ImageReference): Target {
  const [, name, slim = ""] = OS_TAG.exec(current.tag ?? "") ?? [];
  if (name === undefined) return { reason: "The image tag does not name a release line." };
  const numeric = /^\d/.test(name);
  const from = numeric ? codenamesOf(distro).find((row) => row.version === name.split(".")[0])?.codename : name;
  const next = from === undefined ? undefined : nextCodename(distro, from);
  if (next?.status !== "known") return { reason: `Ebb records no successor of the ${distro} release "${name}".` };
  const release = numeric ? next.version : next.codename;
  if (!published(current.repository, release)) return { reason: `"${release}" is not a published tag of this image.` };
  return { tag: `${release}${slim}`, change: `${distro} ${next.from} to ${next.codename}` };
}

export function published(repository: string, tag: string): boolean {
  return baseImageOf(`pkg:docker/${repository}`, tag).status === "known";
}

/**
 * The newer release with the same variant suffix. When that release does not publish the suffix's codename or Alpine
 * minor, the suffix moves forward to the first one it does publish.
 */
export function keepVariant(repository: string, release: string, suffix: string): Target {
  if (published(repository, `${release}${suffix}`)) return { tag: `${release}${suffix}` };
  const parts = suffix.slice(1).split("-");
  for (const [index, part] of parts.entries()) {
    for (const [name, change] of laterVariants(part)) {
      const tag = `${release}-${parts.map((value, at) => (at === index ? name : value)).join("-")}`;
      if (published(repository, tag)) return { tag, change };
    }
  }
  return { reason: `Ebb lists no published "${release}" tag that keeps the "${suffix.slice(1)}" variant.` };
}

/** The variant parts that follow `part`, nearest first: later codenames, or later pinned Alpine minors. */
function laterVariants(part: string): [name: string, change: string][] {
  const alpine = ALPINE.exec(part);
  if (alpine) {
    return Array.from({ length: ALPINE_LOOKAHEAD }, (_, step) => {
      const name = `alpine${alpine[1]}.${Number(alpine[2]) + step + 1}`;
      return [name, `${part} to ${name}`];
    });
  }
  const later: [string, string][] = [];
  for (const family of ["debian", "ubuntu"] as const) {
    for (let next = nextCodename(family, part); next.status === "known"; next = nextCodename(family, next.codename)) {
      later.push([next.codename, `${family} ${part} to ${next.codename}`]);
    }
  }
  return later;
}

/** The tag on `line` is replaced only while the line still names the image the finding reported. */
function rewriteFrom(line: string, edit: ImageEdit, pattern: RegExp): string {
  const match = pattern.exec(line);
  const token = match?.[2];
  if (!match || token === undefined) return line;
  const image = parseImageReference(token);
  if (!image || !sameImage(image, edit.current) || image.tag === undefined) return line;
  return `${match[1]}${token.slice(0, token.lastIndexOf(":") + 1)}${edit.target}${match[3]}`;
}

function sameImage(left: ImageReference, right: ImageReference): boolean {
  return (
    left.registry === right.registry &&
    left.repository === right.repository &&
    left.tag === right.tag &&
    left.digest === right.digest
  );
}

/** The refusal for a finding whose line the edit left unchanged, or undefined when there is nothing to report. */
function refusalFor(
  finding: Finding,
  original: readonly string[],
  updated: readonly string[],
  lines: ReadonlyMap<number, ImageEdit>,
  pattern: RegExp,
): string | undefined {
  const line = finding.location.line;
  if (line === undefined) return undefined;
  const edit = lines.get(line);
  if (edit === undefined) return undefined;
  const index = line - 1;
  return updated[index] === original[index] ? lineRefusal(original[index], edit, pattern) : undefined;
}

/** Why the line was left as it is, or undefined when it still carries the image the finding names. */
function lineRefusal(line: string | undefined, edit: ImageEdit, pattern: RegExp): string | undefined {
  if (line === undefined) return "The finding names no line to rewrite.";
  const match = pattern.exec(line);
  const token = match?.[2];
  if (!match || token === undefined) {
    return pattern === FROM_LINE ? "The line is not a `FROM` instruction." : "The line is not a plain image entry.";
  }
  const image = parseImageReference(token);
  if (!image) return "The line's image reference could not be parsed.";
  if (!sameImage(image, edit.current)) return "The line no longer holds the image the finding names.";
  return undefined;
}

/**
 * A line whose announced end of life is still ahead is supported today: the scan notes the date, and moving it early
 * is a choice, not a repair. The event decides, not the clock (decision 0010); the rule becomes fixable once it is
 * promoted to `end-of-life`. These are the registries the container detector reports Dockerfile images from.
 */
async function scheduledRuleIds(): Promise<Set<string>> {
  const ids = new Set<string>();
  for (const file of [
    "registry/container.json",
    "registry/dotnet.json",
    "registry/elixir.json",
    "registry/deno.json",
  ]) {
    for (const rule of validateRegistryV2(await loadDataFile(file)).rules) {
      if (rule.event === "scheduled-end-of-life") ids.add(rule.id);
    }
  }
  return ids;
}

/**
 * Rewrites the tag of a Dockerfile `FROM` base image, or of a Compose, Kubernetes or workflow job image, when the
 * finding's rule names exactly one successor tag (moved on past a line with an announced end of life), or the image is a Debian release with a successor. The variant suffix
 * is kept. Digest-pinned images, floating lines, devcontainer images, and every ambiguous case are left alone and
 * reported through `refuse` with the reason.
 */
export const dockerfileBaseImageFixer = defineCodemod({
  id: "dockerfile",
  rules: [
    { id: "*", detector: "container" },
    { id: "container.*", detector: "github-actions" },
    { id: "elixir.runtime.*", detector: "github-actions" },
    { id: "deno.runtime.*", detector: "github-actions" },
    { id: "deno.bun.runtime.*", detector: "github-actions" },
  ],
  async plan(result, refuse) {
    const targets = await dockerfileTargets(result.findings, refuse);
    const held = await undatedReason(result.root, "A newer image tag");
    if (held !== undefined) {
      for (const finding of [...targets.values()].flatMap((entry) => entry.findings)) refuse?.(finding, held);
      return [];
    }
    const patches: FilePatch[] = [];
    for (const [path, target] of [...targets].sort(([a], [b]) => a.localeCompare(b))) {
      const patch = await planFile(result.root, path, target, refuse);
      if (patch !== undefined) patches.push(patch);
    }
    return patches;
  },
});

function carriesImage({ detector, ruleId, location }: Finding): boolean {
  const name = basename(location.path);
  if (detector === "container") return DOCKERFILE.test(name) || COMPOSE.test(name) || YAML.test(name);
  return (
    detector === "github-actions" &&
    WORKFLOW_IMAGE_RULE_PREFIXES.some((prefix) => ruleId.startsWith(prefix)) &&
    WORKFLOW.test(location.path)
  );
}

/** The files that carry a fixable image finding, each with the tag edit per line; unfixable findings are refused. */
async function dockerfileTargets(
  findings: readonly Finding[],
  refuse: Refuse | undefined,
): Promise<Map<string, Targets>> {
  let scheduled: Promise<Set<string>> | undefined;
  let rules: Promise<ImageRules> | undefined;
  const targets = new Map<string, Targets>();
  for (const finding of findings) {
    if (!carriesImage(finding)) continue;
    const current = reportedImage(finding);
    // A root filesystem or a RUN install names no FROM line; runtime pins have their own fixer.
    if (!current) continue;
    if ((await (scheduled ??= scheduledRuleIds())).has(finding.ruleId)) continue;
    const edit = editFor(finding, current, await (rules ??= loadImageRules()), refuse);
    if (edit === undefined) continue;
    const entry: Targets = targets.get(finding.location.path) ?? {
      lines: new Map(),
      findings: [],
    };
    entry.lines.set(required(finding.location.line, "the finding line"), edit);
    entry.findings.push(finding);
    targets.set(finding.location.path, entry);
  }
  return targets;
}

/** The tag edit for one finding, or undefined when it cannot be rewritten exactly; the reason is reported through `refuse`. */
function editFor(
  finding: Finding,
  current: ImageReference,
  rules: ImageRules,
  refuse: Refuse | undefined,
): ImageEdit | undefined {
  if (finding.location.line === undefined) {
    refuse?.(finding, "The finding names no line to rewrite.");
    return undefined;
  }
  if (current.digest !== undefined) {
    refuse?.(
      finding,
      "The image is pinned by digest; rewriting the tag would leave the digest pointing at the old image.",
    );
    return undefined;
  }
  const target = lastingTarget(current, rewriteTarget(finding.replacement, current), rules);
  if ("reason" in target) {
    refuse?.(finding, target.reason);
    return undefined;
  }
  return { current, target: target.tag, ...(target.change ? { change: target.change } : {}) };
}

/** The rewritten Dockerfile patch, or undefined when no `FROM` line changes; declined and unchanged findings are reported. */
async function planFile(
  root: string,
  path: string,
  { lines, findings }: Targets,
  refuse: Refuse | undefined,
): Promise<FilePatch | undefined> {
  const decline = (reason: string): undefined => {
    for (const finding of findings) refuse?.(finding, reason);
    return undefined;
  };
  const absolute = resolve(root, path);
  const inside = relative(resolve(root), absolute);
  if (inside.startsWith("..") || isAbsolute(inside)) return decline("The path resolves outside the repository.");
  const before = await readFile(absolute, "utf8").catch(() => undefined);
  if (before === undefined) return decline("The file could not be read.");
  if (!before.endsWith("\n")) return decline("The file does not end with a newline.");

  const pattern = DOCKERFILE.test(basename(path)) ? FROM_LINE : JOB_IMAGE_LINE;
  const original = before.split("\n");
  const warnings: string[] = [];
  let offset = 0;
  const edits = original.flatMap((line, index) => {
    const start = offset;
    offset += line.length + 1;
    const edit = lines.get(index + 1);
    const replacement = edit ? rewriteFrom(line, edit, pattern) : line;
    if (replacement === line) return [];
    if (edit?.change) {
      warnings.push(
        `${path}:${index + 1} moves the base image from ${edit.change}. System packages can change: build the image before merging.`,
      );
    }
    return [{ start, end: start + line.length, replacement }];
  });
  const patch = patchFor(path, before, edits, true);
  const updated = applyEdits(before, edits).split("\n");
  for (const finding of findings) {
    const reason = refusalFor(finding, original, updated, lines, pattern);
    if (reason !== undefined) refuse?.(finding, reason);
  }
  if (patch && warnings.length > 0) patch.warnings = warnings;
  return patch;
}
