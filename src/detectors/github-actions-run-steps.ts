import { validateRegistryV2 } from "@velella/ebb/registry";

import { loadDataFile } from "../ebb-data.js";
import type { DetectorFinding, DetectorUnclassifiedReference } from "../sdk.js";
import type { ImageRules } from "./container/image-lifecycle.js";
import { judgeImage } from "./github-actions-images.js";
import { shellCommands } from "./github-actions-run-commands.js";
import { judgeRuntimeVersion } from "./github-actions-setup.js";
import type { RuntimeSource } from "./github-actions-setup.js";
import { workflowRunScripts } from "./github-actions-workflow-commands.js";
import type { WorkflowRunScript } from "./github-actions-workflow-commands.js";

type Runtime = Omit<RuntimeSource, "component">;

const NODE: Runtime = { runtime: "Node.js", registry: "registry/nodejs.json", purl: "pkg:generic/nodejs" };
const PYTHON: Runtime = { runtime: "Python", registry: "registry/python.json", purl: "pkg:generic/python" };
const RUBY: Runtime = {
  runtime: "Ruby",
  registry: "registry/ruby.json",
  purl: "pkg:generic/ruby",
  plain: (value) => value.replace(/^ruby-/, "").replace(/-?p\d+$/, ""),
};

interface Manager {
  runtime: Runtime;
  verbs: readonly string[];
  /** The argument's prefix, when the manager installs more than one tool. */
  tool?: string;
  /** Every argument is a version, not only the first. */
  many?: boolean;
}

const MANAGERS: Readonly<Record<string, Manager>> = {
  nvm: { runtime: NODE, verbs: ["install", "use"] },
  fnm: { runtime: NODE, verbs: ["install", "use"] },
  volta: { runtime: NODE, verbs: ["install"], tool: "node@", many: true },
  pyenv: { runtime: PYTHON, verbs: ["install"], many: true },
  rbenv: { runtime: RUBY, verbs: ["install"] },
  rvm: { runtime: RUBY, verbs: ["install", "use"] },
};

/** Names that stand for whatever the machine already has. */
const NOT_A_VERSION = new Set(["default", "system"]);

const NODESOURCE = /^(?:https?:\/\/)?(?:deb|rpm)\.nodesource\.com\/setup_(\d+)(?:\.x)?$/;

interface Version {
  source: RuntimeSource;
  value: string;
}

/** The versions one command installs or selects. */
export function commandVersions([name = "", ...args]: string[]): Version[] {
  if (name === "curl" || name === "wget") {
    return args.flatMap((word) => {
      const major = NODESOURCE.exec(word)?.[1];
      return major ? [{ source: { ...NODE, component: "the NodeSource script" }, value: major }] : [];
    });
  }
  const manager = Object.hasOwn(MANAGERS, name) ? MANAGERS[name] : undefined;
  const [verb = "", ...rest] = args;
  if (!manager?.verbs.includes(verb)) return [];
  const redirect = rest.findIndex((word) => /[<>]/.test(word));
  const values = rest
    .slice(0, redirect === -1 ? rest.length : redirect)
    // A backtick substitution is split into words like "`cat", none of which is a version.
    .filter((word) => !word.startsWith("-") && !word.includes("`") && word.startsWith(manager.tool ?? ""))
    .map((word) => word.slice((manager.tool ?? "").length))
    .filter((value) => !NOT_A_VERSION.has(value));
  const source = { ...manager.runtime, component: `${name} ${verb}` };
  return values.slice(0, manager.many ? values.length : 1).map((value) => ({ source, value }));
}

const BOOLEAN_OPTIONS = new Set(
  "rm interactive tty detach init privileged read-only no-healthcheck publish-all quiet oom-kill-disable".split(" "),
);
const VALUE_OPTIONS = new Set(
  (
    "add-host attach cap-add cap-drop cidfile cpus cpu-shares device dns entrypoint env env-file expose gpus " +
    "group-add health-cmd hostname ip ipc label link log-driver log-opt memory memory-swap mount name net network " +
    "network-alias pid platform publish pull restart runtime security-opt shm-size stop-signal sysctl tmpfs ulimit " +
    "user userns volume volumes-from workdir"
  ).split(" "),
);

/** How many of the following words an option of `docker run` takes, or undefined for an option not listed. */
function optionWidth(option: string): number | undefined {
  if (option.startsWith("--")) {
    if (option.includes("=")) return 0;
    const name = option.slice(2);
    if (BOOLEAN_OPTIONS.has(name)) return 0;
    return VALUE_OPTIONS.has(name) ? 1 : undefined;
  }
  const flags = option.slice(1);
  for (const [index, flag] of [...flags].entries()) {
    if ("itdPq".includes(flag)) continue;
    if (!"vepwumhlac".includes(flag)) return undefined;
    return index === flags.length - 1 ? 1 : 0;
  }
  return 0;
}

/** The image of a `docker run`. An unknown option may take a value, so the command is then left alone. */
export function dockerImage([name, ...args]: string[]): string | undefined {
  if (name !== "docker") return undefined;
  const run = args[0] === "container" ? 1 : 0;
  if (args[run] !== "run") return undefined;
  for (let index = run + 1; index < args.length; index += 1) {
    const word = args[index] ?? "";
    if (!word.startsWith("-")) return word;
    const width = optionWidth(word);
    if (width === undefined) return undefined;
    index += width;
  }
  return undefined;
}

/** A literal block maps line by line; another scalar style folds lines, so the text is looked up in the file. */
function lineOf(run: WorkflowRunScript, offset: number, text: string, lines: readonly string[]): number {
  if (run.literal) return run.line + 1 + offset;
  const found = lines.findIndex((line, index) => index >= run.line - 1 && line.includes(text));
  return found === -1 ? run.line : found + 1;
}

/** Judges the versions and images that literal commands of `run` scripts install or run. */
export async function judgeRunSteps(
  contents: string,
  path: string,
  imageRules: ImageRules,
  findings: DetectorFinding[],
  unclassified: DetectorUnclassifiedReference[],
): Promise<void> {
  const lines = contents.split("\n");
  const found: DetectorFinding[] = [];
  for (const run of workflowRunScripts(contents)) {
    if (/^(python|node|perl|ruby)\b/.test(run.shell)) continue;
    for (const command of shellCommands(run.script)) {
      for (const { source, value } of commandVersions(command.words)) {
        const rules = validateRegistryV2(await loadDataFile(source.registry)).rules.filter(
          (rule) => rule.purl === source.purl && !rule.usage,
        );
        const line = lineOf(run, command.line, value, lines);
        const entry = { value, line, expression: value.includes("$") };
        const { finding, reason } = judgeRuntimeVersion(source, entry, path, rules);
        if (finding) found.push(finding);
        if (reason)
          unclassified.push({
            component: source.component,
            reference: `${source.component} ${value}`,
            reason,
            location: { path, line },
          });
      }
      const image = dockerImage(command.words);
      if (image) judgeImage(image, lineOf(run, command.line, image, lines), path, imageRules, found, unclassified);
    }
  }
  findings.push(...new Map(found.map((finding) => [finding.id, finding])).values());
}
