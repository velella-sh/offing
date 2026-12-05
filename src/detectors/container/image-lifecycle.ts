import { codename } from "@velella/ebb/image-variants";
import { isComponentImpactRule } from "../../lifecycle-event.js";
import { loadDataFile } from "../../ebb-data.js";
import { validateRegistryV2, type RegistryV2Rule } from "@velella/ebb/registry";
import { versContains } from "@velella/ebb/vers";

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
const TAG_VERSION = /^(\d+)(?:\.(\d+))?(?:\.(\d+))?(?:-(.+))?$/;
const UNBOUNDED = 999_999;

export function distroCodenameVersion(distro: string, name: string): string | undefined {
  if (distro !== "debian" && distro !== "ubuntu") return undefined;
  const row = codename(distro, name);
  return row?.codename === name ? row.version : undefined;
}

type TagClass =
  | { kind: "versions"; lowest: string; highest: string; version: string }
  | { kind: "unclassified"; reason: string };

/** Replaces a Debian or Ubuntu codename at the start of a Docker Hub tag with its release number, so `debian:buster` reads as `debian:10`. */
function resolveCodename(repository: string, tag: string): string {
  const name = required(tag.split("-")[0], "tag part");
  const release = repository.startsWith("library/")
    ? distroCodenameVersion(repository.slice("library/".length), name)
    : undefined;
  return release === undefined ? tag : tag.replace(name, release);
}

/** The versions a tag can stand for, or why it cannot be read as a release line. */
function classifyTag(tag: string | undefined, digest: string | undefined, extraVariant?: RegExp): TagClass {
  if (tag === undefined) {
    return {
      kind: "unclassified",
      reason: digest
        ? "the image is pinned by digest only, with no tag naming a release line"
        : "the image has no tag, so it follows the latest release",
    };
  }
  const match = TAG_VERSION.exec(tag);
  if (!match) return { kind: "unclassified", reason: `the tag "${tag}" does not name a release line` };
  const [, major, minor, patch, suffix] = match;
  if (
    suffix !== undefined &&
    !suffix.split("-").every((part) => VARIANT.test(part) || extraVariant?.test(part) === true)
  ) {
    return { kind: "unclassified", reason: `the tag "${tag}" has a suffix Offing does not recognize` };
  }
  const lowest = `${major}.${minor ?? "0"}.${patch ?? "0"}`;
  const highest = `${major}.${minor ?? UNBOUNDED}.${patch ?? UNBOUNDED}`;
  const version = [major, minor, patch].filter((part) => part !== undefined).join(".");
  return { kind: "versions", lowest, highest, version };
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
  const all = validateRegistryV2(await loadDataFile("registry/container.json")).rules.filter(isComponentImpactRule);
  const dotnet = validateRegistryV2(await loadDataFile("registry/dotnet.json")).rules.filter(isComponentImpactRule);
  return {
    all,
    rules: rulesByRepository(all),
    dotnetRules: dotnet.filter((rule) => rule.purl === "pkg:generic/dotnet" && rule.id.startsWith("dotnet.runtime.")),
  };
}

export function imageLifecycle(
  image: ImageReference,
  rules: ImageRules,
): {
  rule?: RegistryV2Rule;
  version?: string;
  reason?: string;
} {
  const candidates = rulesFor(image, rules);
  if (!candidates) return {};
  const tag = classifyTag(
    image.registry === "docker.io" && image.tag !== undefined
      ? resolveCodename(image.repository, image.tag)
      : image.tag,
    image.digest,
    image.registry === MICROSOFT_REGISTRY ? DOTNET_VARIANT : undefined,
  );
  if (tag.kind === "unclassified") return { reason: tag.reason };
  const rule = candidates.find((item) => versContains(item.vers, tag.lowest) && versContains(item.vers, tag.highest));
  if (rule) return { rule, version: tag.version };
  if (candidates.some((item) => versContains(item.vers, tag.lowest) || versContains(item.vers, tag.highest))) {
    return {
      reason: `the tag "${image.tag}" is a floating release line that spans supported and unsupported versions`,
    };
  }
  return {};
}

const OS_REPOSITORIES = new Set(["library/debian", "library/ubuntu", "library/alpine"]);

export function isOfficialApplicationImage(image: ImageReference): boolean {
  return (
    image.registry === "docker.io" && image.repository.startsWith("library/") && !OS_REPOSITORIES.has(image.repository)
  );
}
