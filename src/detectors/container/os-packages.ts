import type { RegistryV2Rule } from "@velella/ebb/registry";
import { validateRegistryV2 } from "@velella/ebb/registry";
import { versContains } from "@velella/ebb/purl";

import { loadDataFile } from "../../ebb-data.js";
import { isComponentImpactRule } from "../../lifecycle-event.js";
import { ruleFinding } from "../../rule-finding.js";
import type { DetectorFinding, DetectorUnclassifiedReference } from "../../sdk.js";
import type { InstalledPackage, RootfsPackageDatabase } from "./package-database.js";
import { lineAt, logicalLines, parseDockerfileBuild } from "./parse-dockerfile.js";
import type { DockerfileStage, LogicalLine } from "./parse-dockerfile.js";
import { parseImageReference } from "./parse-image.js";
import type { ImageReference } from "./parse-image.js";

/**
 * System packages installed by `apt`, `apk` and `yum`, judged with Ebb's distribution rules.
 * A package without a matching rule is `no-data`: it is listed as unclassified, never passed as safe.
 */

export type Distribution = "debian" | "ubuntu" | "alpine" | "redhat";
type Manager = "apt" | "apk" | "yum";

export interface InstallLine {
  manager: Manager;
  name: string;
  version?: string;
  line: number;
}

const PURL_TYPE: Record<Distribution, string> = { debian: "deb", ubuntu: "deb", alpine: "apk", redhat: "rpm" };
const MANAGER_TYPE: Record<Manager, string> = { apt: "deb", apk: "apk", yum: "rpm" };

const COMMANDS: Readonly<Record<string, { manager: Manager; verb: string }>> = {
  "apt-get": { manager: "apt", verb: "install" },
  apt: { manager: "apt", verb: "install" },
  apk: { manager: "apk", verb: "add" },
  yum: { manager: "yum", verb: "install" },
};
/** Options whose value is the next word, which is therefore not a package. */
const VALUE_OPTIONS: Record<Manager, ReadonlySet<string>> = {
  apt: new Set(["-t", "-o", "-c", "--target-release", "--option"]),
  apk: new Set(["-t", "-X", "-p", "--virtual", "--repository", "--root"]),
  yum: new Set(["-c", "-x", "--installroot", "--releasever", "--enablerepo", "--disablerepo", "--exclude"]),
};
const PREFIXES = new Set(["sudo", "then", "do", "else", "!", "{", "("]);
const PACKAGE_NAME = /^[A-Za-z0-9][A-Za-z0-9+._-]*$/;
/** A yum argument carries a version only when it ends in a full `version-release.elN`. */
const YUM_VERSIONED = /^(.+?)-(\d[^-]*-[^-]*\.el\d[^-]*?)(?:\.(?:x86_64|aarch64|noarch))?$/;

interface Word {
  text: string;
  offset: number;
}

/** The words of each simple command in a shell line, without redirections. */
function commands(script: string, base: number): Word[][] {
  const result: Word[][] = [[]];
  for (const match of script.matchAll(/&&|\|\||[;|]|\d*>>?(?:&\d)?|[^\s;|&<>]+|[&<]/g)) {
    const text = match[0];
    if (/^(?:&&|\|\||[;|&])$/.test(text)) result.push([]);
    else if (/^\d*>|^<$/.test(text)) result.push([]);
    else result.at(-1)?.push({ text: text.replace(/^(["'])(.*)\1$/, "$2"), offset: base + match.index });
  }
  return result;
}

function packageOf(manager: Manager, word: string): { name: string; version?: string } | undefined {
  if (manager === "yum") {
    const versioned = YUM_VERSIONED.exec(word);
    if (versioned?.[1] && versioned[2]) return { name: versioned[1], version: versioned[2] };
    return PACKAGE_NAME.test(word) ? { name: word } : undefined;
  }
  // `name=1.2` pins; `name~1.2` and `name>1.2` are constraints, and `name/bookworm` selects a release.
  const match = /^([^=~<>/]+)(?:(=)([^=~<>]+)|[~<>/].*)?$/.exec(word);
  if (!match?.[1] || !PACKAGE_NAME.test(match[1])) return undefined;
  const version = match[2] && match[3] && !/[$*]/.test(match[3]) ? match[3] : undefined;
  return { name: match[1], ...(version === undefined ? {} : { version }) };
}

function commandInstalls(words: readonly Word[], logical: LogicalLine): InstallLine[] {
  const start = words.findIndex(({ text }) => !PREFIXES.has(text) && !/^[A-Za-z_]\w*=/.test(text));
  const command = COMMANDS[words[start]?.text ?? ""];
  if (!command) return [];
  const { manager, verb } = command;
  const found: InstallLine[] = [];
  let installing = false;
  for (let index = start + 1; index < words.length; index += 1) {
    const word = words[index];
    if (!word) continue;
    if (word.text.startsWith("-")) {
      if (VALUE_OPTIONS[manager].has(word.text)) index += 1;
    } else if (!installing) {
      if (word.text !== verb) break;
      installing = true;
    } else {
      const parsed = packageOf(manager, word.text);
      if (parsed) found.push({ manager, ...parsed, line: lineAt(logical, word.offset) });
    }
  }
  return found;
}

/** shortcut: shell-form `RUN` only; read heredoc bodies and exec form when a real Dockerfile needs them. */
function runInstalls(logical: LogicalLine): InstallLine[] {
  const run = /^RUN\s+(?:--\S+\s+)*([\s\S]+)$/i.exec(logical.text);
  if (!run?.[1] || run[1].startsWith("[")) return [];
  return commands(run[1], logical.text.length - run[1].length).flatMap((words) => commandInstalls(words, logical));
}

/** The distribution an image reference states. Nothing is guessed from the package manager alone. */
export function imageDistribution(image: ImageReference): Distribution | undefined {
  const { registry, repository, tag = "" } = image;
  if (
    /^(?:redhat\/)?ubi\d+(?:[-/]|$)/.test(repository) &&
    /^(?:docker\.io|registry(?:\.access)?\.redhat\.(?:com|io))$/.test(registry)
  )
    return "redhat";
  if (registry !== "docker.io" || !repository.startsWith("library/")) return undefined;
  const name = repository.slice("library/".length);
  if (name === "debian" || name === "ubuntu" || name === "alpine") return name;
  if (/(?:^|-)alpine(?:\d|-|$)/.test(tag)) return "alpine";
  return /(?:^|-)(?:buster|bullseye|bookworm|trixie)(?:-|$)/.test(tag) ? "debian" : undefined;
}

function stageDistribution(stages: readonly DockerfileStage[], line: number): Distribution | undefined {
  let stage = [...stages].reverse().find((candidate) => candidate.line < line);
  while (stage?.parent !== undefined) stage = stages[stage.parent];
  const image = stage === undefined ? undefined : parseImageReference(stage.resolved);
  return image === undefined ? undefined : imageDistribution(image);
}

function groupBy<T>(items: readonly T[], key: (item: T) => string): Map<string, T[]> {
  const groups = new Map<string, T[]>();
  for (const item of items) groups.set(key(item), [...(groups.get(key(item)) ?? []), item]);
  return groups;
}

export type DistributionRules = ReadonlyMap<string, readonly RegistryV2Rule[]>;

export async function loadDistributionRules(): Promise<DistributionRules> {
  const rules = validateRegistryV2(await loadDataFile("registry/distro.json")).rules.filter(isComponentImpactRule);
  return groupBy(rules, (rule) => rule.purl);
}

export function distributionRule(
  rules: DistributionRules,
  distribution: Distribution,
  name: string,
  version: string,
): RegistryV2Rule | undefined {
  const purl = `pkg:${PURL_TYPE[distribution]}/${distribution}/${name.toLowerCase()}`;
  return rules.get(purl)?.find((rule) => {
    try {
      return versContains(rule.vers, version);
    } catch {
      return false;
    }
  });
}

export interface PackageResults {
  findings: DetectorFinding[];
  unclassified: DetectorUnclassifiedReference[];
}

/** Judge every package a Dockerfile installs, at the line that names it. */
export function judgeDockerfilePackages(contents: string, path: string, rules: DistributionRules): PackageResults {
  const results: PackageResults = { findings: [], unclassified: [] };
  const { stages } = parseDockerfileBuild(contents);
  if (stages.length === 0) return results;
  for (const install of logicalLines(contents).flatMap(runInstalls)) {
    const { name, version, line, manager } = install;
    const stated = stageDistribution(stages, line);
    const distribution = stated && PURL_TYPE[stated] === MANAGER_TYPE[manager] ? stated : undefined;
    const rule = distribution && version ? distributionRule(rules, distribution, name, version) : undefined;
    if (rule) {
      results.findings.push(ruleFinding(rule, path, line, `${path} installs ${name} ${version}. ${rule.summary}`));
      continue;
    }
    const reason = !distribution
      ? "the base image does not state a supported distribution"
      : !version
        ? "the install line does not pin a version"
        : `Ebb has no lifecycle rule for this ${distribution} version`;
    results.unclassified.push({
      component: name,
      reference: version === undefined ? name : `${name}=${version}`,
      reason: `no-data: ${reason}`,
      location: { path, line },
    });
  }
  return results;
}

const OS_RELEASE_DISTRIBUTIONS: Readonly<Record<string, Distribution>> = {
  debian: "debian",
  ubuntu: "ubuntu",
  alpine: "alpine",
  rhel: "redhat",
};
const MAXIMUM_NAMED = 10;

/** One `no-data` entry per database, so an image with hundreds of unknown packages stays readable. */
function unknownInstalled(path: string, names: readonly string[], total: number): DetectorUnclassifiedReference {
  const rest = names.length - MAXIMUM_NAMED;
  return {
    component: "os-packages",
    reference: `${names.length} of ${total} installed packages`,
    reason: `no-data: Ebb has no lifecycle rule for ${names.slice(0, MAXIMUM_NAMED).join(", ")}${rest > 0 ? ` and ${rest} more` : ""}`,
    location: { path },
  };
}

function installedFinding(rule: RegistryV2Rule, item: InstalledPackage): DetectorFinding {
  const { name, version, path, line } = item;
  const finding = ruleFinding(rule, path, line ?? 1, `${path} has ${name} ${version} installed. ${rule.summary}`);
  return line === undefined ? { ...finding, id: `${rule.id}:${path}:${name}`, location: { path } } : finding;
}

/** Judge the packages a root filesystem's database lists, against the distribution its `os-release` names. */
export function judgeInstalledPackages(
  database: RootfsPackageDatabase,
  osId: string | undefined,
  rules: DistributionRules,
): PackageResults {
  const distribution = OS_RELEASE_DISTRIBUTIONS[osId ?? ""];
  const results: PackageResults = { findings: [], unclassified: [] };
  for (const [path, items] of groupBy(database.installed, (item) => item.path)) {
    const unknown: string[] = [];
    for (const item of items) {
      const rule = distribution && distributionRule(rules, distribution, item.name, item.version);
      if (rule) results.findings.push(installedFinding(rule, item));
      else unknown.push(item.name);
    }
    if (unknown.length > 0) results.unclassified.push(unknownInstalled(path, unknown, items.length));
  }
  for (const path of database.unread) {
    results.unclassified.push({
      component: "os-packages",
      reference: "package database",
      reason: "no-data: the package database could not be read",
      location: { path },
    });
  }
  return results;
}
