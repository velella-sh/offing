import type { AnswerBlock } from "../answer-check/contracts.js";
import type { GuardPackage } from "../guard-parse.js";
import { parseInstall } from "../guard-parse.js";

type Location = { line: number; sections: readonly string[]; block: number };
export type Instruction =
  | (Location & { kind: "package"; dependency: GuardPackage })
  | (Location & { kind: "typed" | "runtime"; path: string; content: string })
  | (Location & { kind: "historical" | "unknown"; reason: string });

const installFlags = new Set(["--save", "--save-dev", "--save-exact", "--global", "-D", "-E", "-g"]);
const registryPackage = /^(?:@[\w.-]+\/)?[\w.-]+(?:@[\w.+-]+|==[\w.+-]+)?$/;
const managerNames = new Map([["pip3", "pip"]]);

function shellTokens(command: string): string[] {
  return command
    .trim()
    .replace(/^\$\s+/, "")
    .split(/\s+/)
    .map((token) => {
      const quote = token[0];
      return (quote === "'" || quote === '"') && token.endsWith(quote) ? token.slice(1, -1) : token;
    });
}

function installInputs(tokens: string[]): GuardPackage[] {
  const [manager, verb, ...args] = tokens;
  if (!manager || !verb || !args.length) return [];
  const packages = args.filter((arg) => !installFlags.has(arg));
  if (!packages.every((arg) => !arg.startsWith("-") && registryPackage.test(arg) && arg.length <= 256)) return [];
  try {
    const request = parseInstall(managerNames.get(manager) ?? manager, [verb, ...packages]);
    const entries = request.arguments.flatMap((arg) => (arg.package ? [arg.package] : []));
    return entries.length === packages.length ? entries : [];
  } catch {
    return [];
  }
}

function shellInstructions(content: string, location: Location): Instruction[] {
  const tokens = shellTokens(content);
  const [manager, verb, version] = tokens;
  const path = manager === "nvm" ? ".nvmrc" : manager === "pyenv" ? ".python-version" : undefined;
  if (
    path &&
    (verb === "use" || verb === "install") &&
    tokens.length === 3 &&
    version &&
    /^v?\d+(?:\.\d+){0,2}$/.test(version)
  ) {
    return [{ ...location, kind: "runtime", path, content: version + "\n" }];
  }
  const packages = installInputs(tokens);
  if (!packages.length) return [{ ...location, kind: "unknown", reason: "unsupported-command" }];
  return packages.map((dependency) => ({ ...location, kind: "package", dependency }));
}

export function classifyInstruction(block: AnswerBlock): Instruction[] {
  const location = { sections: block.sections, line: block.line, block: block.number };
  if (block.historical) return [{ ...location, kind: "historical", reason: "historical-or-negative-example" }];
  if (block.kind === "prose") return [{ ...location, kind: "unknown", reason: "ambiguous-prose" }];
  if (block.kind === "unavailable")
    return [{ ...location, kind: "unknown", reason: block.reason ?? "unsupported-block" }];
  if (block.kind === "typed" && block.virtualPath) {
    return [{ ...location, line: block.contentLine, kind: "typed", path: block.virtualPath, content: block.content }];
  }
  return block.content.split("\n").flatMap((literal, index) => {
    const content = literal.trim();
    if (!content || content.startsWith("#")) return [];
    return shellInstructions(content, { ...location, line: block.contentLine + index });
  });
}
