import { realpath } from "node:fs/promises";
import { resolve } from "node:path";
import process from "node:process";

import { MAX_ANSWER_BYTES } from "../answer-check/contracts.js";
import { checkAnswer } from "../answer-check/index.js";
import { renderAnswerMarkdown } from "../answer-check/report.js";
import { checkSnippet, MAX_SNIPPET_CONTENT_BYTES, SnippetInputError, snippetInputProblem } from "../check-snippet.js";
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

export function readStream(stream: NodeJS.ReadableStream): Promise<string> {
  return new Promise<string>((resolveSnippet, rejectSnippet) => {
    const chunks: Buffer[] = [];
    stream.on("data", (chunk: Buffer) => chunks.push(chunk));
    stream.on("end", () => resolveSnippet(Buffer.concat(chunks).toString("utf8")));
    stream.on("error", rejectSnippet);
  });
}

const MARKDOWN_USAGE = "offing check-snippet --markdown <file|-> [--json]";

async function readMarkdownStdin(): Promise<string> {
  const chunks: Buffer[] = [];
  let size = 0;
  for await (const bytes of process.stdin as AsyncIterable<Buffer>) {
    size += bytes.length;
    if (size > MAX_ANSWER_BYTES) throw new SnippetInputError("Markdown input exceeds 1,000,000 bytes.");
    chunks.push(bytes);
  }
  return Buffer.concat(chunks).toString("utf8");
}

async function markdownInput(input: string): Promise<string> {
  if (input === "-") {
    if (process.stdin.isTTY) throw new SnippetInputError("Pipe a Markdown answer to check-snippet --markdown -.");
    return readMarkdownStdin();
  }
  const content = await readRunnerText(input, MAX_ANSWER_BYTES);
  if (content === undefined)
    throw new SnippetInputError("Markdown input must be a readable regular file of at most 1,000,000 bytes.");
  return content;
}

async function runMarkdown(args: readonly string[], ctx: CommandContext, json: boolean): Promise<number> {
  const operands = args.slice(1).filter((arg) => arg !== "--json");
  const [flag, input] = operands;
  if (operands.length !== 2 || flag !== "--markdown" || !input || (input !== "-" && input.startsWith("-")))
    return ctx.fail("usage", `Usage: ${MARKDOWN_USAGE}`);
  try {
    const report = await checkAnswer(await markdownInput(input));
    if (report.truncated === "byte-limit") throw new SnippetInputError("Markdown input exceeds 1,000,000 bytes.");
    process.stdout.write(`${json ? JSON.stringify(report, null, 2) : renderAnswerMarkdown(report)}\n`);
    if (report.counts.errors) return 5;
    return report.truncated ? 3 : 0;
  } catch (error) {
    if (error instanceof SnippetInputError) return ctx.failError(error);
    throw error;
  }
}

export const command: CliCommand = {
  name: "check-snippet",
  flags: ["--path", "--project-file", "--markdown", "--json"],
  example: "offing check-snippet --path Dockerfile < Dockerfile.new",
  usage: [
    "  offing check-snippet --path <path> [--project-file <path>] [--json]   # check a snippet from stdin, with optional project evidence",
    `  ${MARKDOWN_USAGE}`,
  ],
  usageSlots: [38, 38.5],
  run(args, ctx) {
    return afterGates("check-snippet", args, ctx, async (state) => {
      if (state.args.includes("--markdown")) return runMarkdown(state.args, ctx, state.json);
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
          : [
              check.message,
              ...check.findings.map(({ replacement, ...finding }) =>
                renderFindingText(replacement === null ? finding : { ...finding, replacement }),
              ),
            ].join("\n\n");
        process.stdout.write(`${text}\n`);
        return 0;
      } catch (error) {
        if (error instanceof SnippetInputError) return ctx.failError(error);
        throw error;
      }
    });
  },
};
