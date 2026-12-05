import { realpath } from "node:fs/promises";
import { resolve } from "node:path";
import process from "node:process";

import {
  checkSnippet,
  MAX_SNIPPET_CONTENT_BYTES,
  SnippetInputError,
  snippetInputProblem,
  type SnippetFinding,
} from "../check-snippet.js";
import { relativePosix } from "../paths.js";
import { renderFindingText } from "../reporters.js";
import { readRunnerText } from "../test-runners/files.js";
import { afterGates } from "./runtime.js";
import type { CliCommand, CommandContext } from "./types.js";

const SNIPPET_USAGE =
  "Usage: offing check-snippet --path <path> [--project-file <path>] [--json]   # the snippet content arrives on stdin";

/** The snippet and optional project evidence paths, or the exit code of the usage failure. */
export function snippetArguments(
  args: readonly string[],
  ctx: CommandContext,
): { path: string; projectFile?: string } | number {
  const paths = new Map<string, string>();
  for (let index = 1; index < args.length; index += 1) {
    const argument = args[index];
    if (argument === undefined) continue;
    if (argument === "--path" || argument === "--project-file") {
      const value = args[index + 1];
      if (value === undefined || value.startsWith("-"))
        return ctx.fail("usage", `${argument} needs a repository-relative path.`, `\n${SNIPPET_USAGE}`);
      paths.set(argument, value);
      index += 1;
    } else if (argument !== "--json") {
      return ctx.fail("usage", SNIPPET_USAGE);
    }
  }
  const path = paths.get("--path");
  if (!path)
    return ctx.fail(
      "usage",
      "Missing --path, the intended repository-relative path of the snippet.",
      `\n${SNIPPET_USAGE}`,
    );
  const projectFile = paths.get("--project-file");
  return { path, ...(projectFile ? { projectFile } : {}) };
}

async function loadProjectFile(path: string) {
  const problem = snippetInputProblem(path, "");
  if (problem) throw new SnippetInputError(`Invalid project file: ${problem}`);
  const root = await realpath(process.cwd());
  const file = resolve(root, path);
  const relative = relativePosix(root, file);
  if (snippetInputProblem(relative, "") || (await realpath(file).catch(() => undefined)) !== file) {
    throw new SnippetInputError("Project file must be a readable regular file without symbolic links.");
  }
  const content = await readRunnerText(file, MAX_SNIPPET_CONTENT_BYTES);
  if (content === undefined)
    throw new SnippetInputError("Project file must be a readable regular file of at most 1 MB.");
  return { path: relative, content };
}

function renderSnippetFinding({ replacement, runtime, ...finding }: SnippetFinding): string {
  const base = renderFindingText(replacement === null ? finding : { ...finding, replacement });
  if (!runtime) return base;
  const targets = runtime.targets.map(
    ({ applies, declared, path, line }) =>
      `- ${declared} at ${path}:${line} (${applies ? "rule applies" : "outside rule range"})`,
  );
  const removal = runtime.removalVersion === undefined ? [] : [`Removed from: ${runtime.removalVersion}`];
  return [base, "", "Declared runtime targets:", ...targets, ...removal].join("\n");
}

export function readStream(stream: NodeJS.ReadableStream): Promise<string> {
  return new Promise<string>((resolveSnippet, rejectSnippet) => {
    const chunks: Buffer[] = [];
    stream.on("data", (chunk: Buffer) => chunks.push(chunk));
    stream.on("end", () => resolveSnippet(Buffer.concat(chunks).toString("utf8")));
    stream.on("error", rejectSnippet);
  });
}

export const command: CliCommand = {
  name: "check-snippet",
  flags: ["--path", "--project-file", "--json"],
  example: "offing check-snippet --path Dockerfile < Dockerfile.new",
  usage: [
    "  offing check-snippet --path <path> [--project-file <path>] [--json]   # check a snippet from stdin, with optional project evidence",
  ],
  usageSlots: [38],
  run(args, ctx) {
    return afterGates("check-snippet", args, ctx, async (state) => {
      const options = snippetArguments(state.args, ctx);
      if (typeof options === "number") return options;
      if (process.stdin.isTTY)
        return ctx.fail(
          "usage",
          "check-snippet reads the snippet content from stdin. Pipe it, for example: cat Dockerfile | offing check-snippet --path Dockerfile.",
        );
      try {
        const content = await readStream(process.stdin);
        const project = options.projectFile ? await loadProjectFile(options.projectFile) : undefined;
        const check = await checkSnippet({ path: options.path, content, ...(project ? { project } : {}) });
        const text = state.json
          ? JSON.stringify(check, null, 2)
          : [check.message, ...check.findings.map(renderSnippetFinding)].join("\n\n");
        process.stdout.write(`${text}\n`);
        return 0;
      } catch (error) {
        if (error instanceof SnippetInputError) return ctx.failError(error);
        throw error;
      }
    });
  },
};
