import { codename } from "@velella/ebb/compat";
import { isComponentImpactRule } from "../../lifecycle-event.js";
import { loadDataFile } from "../../ebb-data.js";
import { validateRegistryV2, type RegistryV2Rule } from "@velella/ebb/registry";
import { versContains } from "@velella/ebb/purl";
import semver from "semver";

import { required } from "../../required.js";
import type { ImageReference } from "./parse-image.js";

const VARIANT =
  /^(?:alpine(?:\d+(?:\.\d+)*)?|slim|bookworm|bullseye|buster|stretch|trixie|jessie|jammy|noble|focal|oracle|oraclelinux\d*|debian|ubuntu|minimal)$/;

/** Extra suffix parts that mcr.microsoft.com/dotnet tags carry: CPU architectures, image flavors, distros, and Windows builds. */
const DOTNET_VARIANT =
  /^(?:amd64|arm64v8|arm64|arm32v7|chiseled|extra|composite|distroless|cbl|mariner\d+(?:\.\d+)?|azurelinux\d+(?:\.\d+)?|nanoserver|windowsservercore|ltsc20\d\d|\d{4})$/;
/**
 * The .NET images Microsoft publishes on its own registry. Their tags name the .NET release line (`sdk:6.0`,
 * `aspnet:6.0-alpine`), so they are judged with the `dotnet` runtime rules instead of a copy of them (decision in
 * docs/detectors/container.md). `dotnet/core/*` is where the same images lived before .NET 5.
 */
const MICROSOFT_REGISTRY = "mcr.microsoft.com";
const DOTNET_IMAGES = new Set(
  ["sdk", "aspnet", "runtime", "runtime-deps"].flatMap((name) => [`dotnet/${name}`, `dotnet/core/${name}`]),
);
interface RuntimeImage {
  file: string;
  rules: ReadonlyArray<{ purl: string; prefix: string }>;
  /** Leading tag variants these images publish before the version (`denoland/deno:alpine-1.46.3`). */
  stripPrefix?: RegExp;
  /** Extra suffix parts these images publish after the version (`elixir:1.16.3-otp-26.2.5-alpine`). */
  variant?: RegExp;
}

/** Official language images whose tags name a runtime release line, judged with that runtime's rules. */
const RUNTIME_IMAGES: Readonly<Record<string, RuntimeImage>> = {
  "library/elixir": {
    file: "registry/elixir.json",
    rules: [
      { purl: "pkg:generic/elixir", prefix: "elixir.runtime." },
      { purl: "pkg:generic/erlang", prefix: "elixir.erlang." },
    ],
    stripPrefix: /^otp-(?=\d)/,
    variant: /^(?:otp|\d+(?:\.\d+){0,3})$/,
  },
  "denoland/deno": {
    file: "registry/deno.json",
    rules: [{ purl: "pkg:generic/deno", prefix: "deno.runtime." }],
    stripPrefix: /^(?:alpine|debian|ubuntu|distroless|bin)-/,
    variant: /^distroless$/,
  },
  "oven/bun": {
    file: "registry/deno.json",
    rules: [{ purl: "pkg:generic/bun", prefix: "deno.bun.runtime." }],
    variant: /^distroless$/,
  },
};
const OTP_SUFFIX = /-otp-(\d+(?:\.\d+){0,3})(?:-|$)/;
const TAG_VERSION = /^(\d+)(?:\.(\d+))?(?:\.(\d+))?(?:-(.+))?$/;
const UNBOUNDED = 999_999;

export function distroCodenameVersion(distro: string, name: string): string | undefined {
  if (distro !== "debian" && distro !== "ubuntu") return undefined;
  const row = codename(distro, name);
  return row?.codename === name ? row.version : undefined;
}

type TagClass =
  { kind: "versions"; lowest: string; highest: string; version: string } | { kind: "unclassified"; reason: string };

/** Replaces a Debian or Ubuntu codename at the start of a Docker Hub tag with its release number, so `debian:buster` reads as `debian:10`. */
function resolveCodename(repository: string, tag: string): string {
  const name = required(tag.split("-")[0], "tag part");
  const release = repository.startsWith("library/")
    ? distroCodenameVersion(repository.slice("library/".length), name)
    : undefined;
  return release === undefined ? tag : tag.replace(name, release);
}

/** The versions a tag can stand for, or why it cannot be read as a release line. */
function classifyTag(
  tag: string | undefined,
  digest: string | undefined,
  extraVariant?: RegExp,
  displayTag: string | undefined = tag,
): TagClass {
  if (tag === undefined) {
    return {
      kind: "unclassified",
      reason: digest
        ? "the image is pinned by digest only, with no tag naming a release line"
        : "the image has no tag, so it follows the latest release",
    };
  }
  const match = TAG_VERSION.exec(tag);
  if (!match) return { kind: "unclassified", reason: `the tag "${displayTag ?? tag}" does not name a release line` };
  const [, major, minor, patch, suffix] = match;
  if (
    suffix !== undefined &&
    !suffix.split("-").every((part) => VARIANT.test(part) || extraVariant?.test(part) === true)
  ) {
    return { kind: "unclassified", reason: `the tag "${displayTag ?? tag}" has a suffix Offing does not recognize` };
  }
  const lowest = `${major}.${minor ?? "0"}.${patch ?? "0"}`;
  const highest = `${major}.${minor ?? UNBOUNDED}.${patch ?? UNBOUNDED}`;
  const version = [major, minor, patch].filter((part) => part !== undefined).join(".");
  return { kind: "versions", lowest, highest, version };
}

function tagVariant(image: ImageReference): RegExp | undefined {
  if (image.registry === MICROSOFT_REGISTRY && DOTNET_IMAGES.has(image.repository)) return DOTNET_VARIANT;
  if (image.registry !== "docker.io") return undefined;
  return RUNTIME_IMAGES[image.repository]?.variant;
}

function runtimeTag(image: ImageReference, tag: string): string {
  if (image.registry !== "docker.io") return tag;
  const prefix = RUNTIME_IMAGES[image.repository]?.stripPrefix;
  return prefix === undefined ? tag : tag.replace(prefix, "");
}

function otpBounds(tag: string): { lowest: string; highest: string; version: string } | undefined {
  const match = OTP_SUFFIX.exec(tag);
  if (!match) return undefined;
  // Ebb rules use three-part semver, so a four-part OTP build is judged by its release line.
  const parts = required(match[1], "OTP version").split(".").slice(0, 3);
  const [major, minor, patch] = parts;
  return {
    version: parts.join("."),
    lowest: `${major}.${minor ?? "0"}.${patch ?? "0"}`,
    highest: `${major}.${minor ?? UNBOUNDED}.${patch ?? UNBOUNDED}`,
  };
}

function rulesByRepository(rules: readonly RegistryV2Rule[]): Map<string, RegistryV2Rule[]> {
  const map = new Map<string, RegistryV2Rule[]>();
  for (const rule of rules) {
    const repository = rule.purl.replace(/^pkg:docker\//, "");
    map.set(repository, [...(map.get(repository) ?? []), rule]);
  }
  return map;
}

/** The rules for a Docker Hub image, or the .NET runtime rules for a Microsoft .NET image. */
export function rulesFor(
  image: ImageReference,
  { rules, dotnetRules }: ImageRules,
): readonly RegistryV2Rule[] | undefined {
  if (image.registry === "docker.io") return rules.get(image.repository);
  if (image.registry === MICROSOFT_REGISTRY && DOTNET_IMAGES.has(image.repository)) return dotnetRules;
  return undefined;
}

export interface ImageRules {
  readonly all: readonly RegistryV2Rule[];
  readonly rules: ReadonlyMap<string, RegistryV2Rule[]>;
  readonly dotnetRules: readonly RegistryV2Rule[];
}

export async function loadImageRules(): Promise<ImageRules> {
  const [container, dotnet] = await Promise.all([
    loadDataFile("registry/container.json"),
    loadDataFile("registry/dotnet.json"),
  ]);
  const all = validateRegistryV2(container).rules.filter(isComponentImpactRule);
  const registries = new Map<string, RegistryV2Rule[]>();
  for (const file of new Set(Object.values(RUNTIME_IMAGES).map(({ file }) => file))) {
    registries.set(file, validateRegistryV2(await loadDataFile(file)).rules.filter(isComponentImpactRule));
  }
  const rules = rulesByRepository(all);
  const runtimeRules: RegistryV2Rule[] = [];
  for (const [repository, image] of Object.entries(RUNTIME_IMAGES)) {
    const matching = (registries.get(image.file) ?? []).filter((rule) =>
      image.rules.some((source) => rule.purl === source.purl && rule.id.startsWith(source.prefix)),
    );
    if (matching.length === 0) continue;
    rules.set(repository, matching);
    runtimeRules.push(...matching);
  }
  return {
    all: [...all, ...runtimeRules],
    rules,
    dotnetRules: validateRegistryV2(dotnet)
      .rules.filter(isComponentImpactRule)
      .filter((rule) => rule.purl === "pkg:generic/dotnet" && rule.id.startsWith("dotnet.runtime.")),
  };
}

function ruleOverlapsTag(vers: string, lowest: string, highest: string): boolean {
  if (vers.startsWith("vers:semver/")) {
    const range = vers.slice("vers:semver/".length).replaceAll("|", " ").trim();
    try {
      return semver.intersects(range, `>=${lowest} <=${highest}`);
    } catch {
      // Fall back to endpoint checks for constraints semver cannot parse.
    }
  }
  return versContains(vers, lowest) || versContains(vers, highest);
}

export interface ImageLifecycleResult {
  rule?: RegistryV2Rule;
  version?: string;
  extra?: ReadonlyArray<{ rule: RegistryV2Rule; version: string }>;
  reason?: string;
}

export function lifecycleMatches(
  result: ImageLifecycleResult,
): ReadonlyArray<{ rule: RegistryV2Rule; version: string }> {
  const primary = result.rule && result.version !== undefined ? [{ rule: result.rule, version: result.version }] : [];
  return [...primary, ...(result.extra ?? [])];
}

export function imageLifecycle(image: ImageReference, rules: ImageRules): ImageLifecycleResult {
  const candidates = rulesFor(image, rules);
  if (!candidates) return {};
  const resolvedTag =
    image.registry === "docker.io" && image.tag !== undefined
      ? resolveCodename(image.repository, image.tag)
      : image.tag;
  const tag = classifyTag(
    resolvedTag === undefined ? undefined : runtimeTag(image, resolvedTag),
    image.digest,
    tagVariant(image),
    image.tag,
  );
  if (tag.kind === "unclassified") return { reason: tag.reason };
  const extra: Array<{ rule: RegistryV2Rule; version: string }> = [];
  const otp =
    image.registry === "docker.io" && image.repository === "library/elixir" && resolvedTag !== undefined
      ? otpBounds(resolvedTag)
      : undefined;
  if (otp) {
    const otpRule = candidates.find(
      (item) =>
        item.id.startsWith("elixir.erlang.") &&
        versContains(item.vers, otp.lowest) &&
        versContains(item.vers, otp.highest),
    );
    if (otpRule) extra.push({ rule: otpRule, version: otp.version });
  }
  const extraField = extra.length > 0 ? { extra } : {};
  const rule = candidates.find((item) => versContains(item.vers, tag.lowest) && versContains(item.vers, tag.highest));
  if (rule) return { rule, version: tag.version, ...extraField };
  if (candidates.some((item) => ruleOverlapsTag(item.vers, tag.lowest, tag.highest))) {
    return {
      reason: `the tag "${image.tag}" is a floating release line that spans supported and unsupported versions`,
      ...extraField,
    };
  }
  return extraField;
}

const OS_REPOSITORIES = new Set(["library/debian", "library/ubuntu", "library/alpine"]);

export function isOfficialApplicationImage(image: ImageReference): boolean {
  return (
    image.registry === "docker.io" && image.repository.startsWith("library/") && !OS_REPOSITORIES.has(image.repository)
  );
}
