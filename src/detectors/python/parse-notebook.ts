import { findNodeAtLocation, parseTree, type Node, type ParseError } from "jsonc-parser";

import { parseRequirement } from "./shared.js";
import type { NotebookLocation } from "./types.js";

/**
 * Pure reader for one `.ipynb` document (nbformat 4). The notebook is untrusted input: its JSON is parsed and its
 * literal cell text is read; no cell, magic, or shell command is ever run, and outputs are ignored.
 */

/** One line of a code cell, with where it sits in the notebook file. */
export interface NotebookLine {
  text: string;
  line: number;
  notebook: Required<NotebookLocation>;
}

export interface NotebookPackage {
  name: string;
  constraint: string;
  source: NotebookLine;
}

export interface Notebook {
  /** Python code of every cell in order, with magics and shell commands blanked. */
  code: NotebookLine[];
  packages: NotebookPackage[];
  /** `python` entries of `%conda install`. */
  condaPython: Omit<NotebookPackage, "name">[];
  kernel?: { version: string; line: number; jsonPointer: string };
}

/** Cell magics whose body is still Python. Any other `%%` cell (bash, html, sql) is another language. */
const PYTHON_CELL_MAGICS = /^\s*%%(?:time|timeit|capture|prun|snakeviz|wandb|memit)\b/;
const MAGIC_LINE = /^(\s*)[%!]/;
const INSTALL = /^\s*[%!]\s*(?:(?:python3?|\{sys\.executable\})\s+-m\s+)?(pip3?|conda)\s+install\s+(.*)$/;
/** Options whose value is the next word, so that word is not a package. */
const VALUE_OPTIONS = new Set(
  "-r --requirement -c --constraint --channel -i --index-url --extra-index-url -f --find-links -t --target -e --editable -n --name -p --prefix --trusted-host --platform --python-version --only-binary --no-binary --progress-bar --timeout --retries --proxy --cache-dir".split(
    " ",
  ),
);

/** The argument words of one install command, up to a comment, pipe, redirection, or second command. */
function installWords(command: string): string[] {
  const words: string[] = [];
  let skip = false;
  for (const [raw] of command.matchAll(/"[^"]*"|'[^']*'|[^\s"']+/g)) {
    if (/^(?:#|;|&|\||\d?>)/.test(raw)) break;
    const last = raw.endsWith(";");
    const word = raw.replace(/;$/, "").replace(/^(["'])(.*)\1$/, "$2");
    if (skip) skip = false;
    else if (word.startsWith("-")) skip = VALUE_OPTIONS.has(word);
    else words.push(word);
    if (last) break;
  }
  return words;
}

function addInstall(notebook: Notebook, manager: string, word: string, source: NotebookLine): void {
  // Variables, paths, URLs, and local archives do not name a package.
  if (/[{}$/\\]|\.(?:whl|txt|zip|gz)$/i.test(word)) return;
  const conda = manager === "conda";
  // Conda writes `channel::name=1.2=build`; one `=` is its version match.
  const spec = conda ? word.replace(/^.*::/, "").replace(/^([A-Za-z0-9._-]+)=(?!=)([^=]+)(?:=.*)?$/, "$1==$2") : word;
  const requirement = parseRequirement(spec);
  if (!requirement || (requirement.constraint && !/^[<>=!~@]/.test(requirement.constraint))) return;
  if (requirement.name !== "python") notebook.packages.push({ ...requirement, source });
  else if (conda && requirement.constraint) notebook.condaPython.push({ constraint: requirement.constraint, source });
}

function readCommand(notebook: Notebook, text: string, source: NotebookLine): void {
  const [, manager, rest] = INSTALL.exec(text) ?? [];
  if (manager && rest !== undefined) for (const word of installWords(rest)) addInstall(notebook, manager, word, source);
}

/** The triple quote still open after `text`, or "" outside a string. */
function openQuote(open: string, text: string): string {
  let quote = open;
  for (const [mark] of text.matchAll(/"""|'''/g)) quote = quote === "" ? mark : quote === mark ? "" : quote;
  return quote;
}

/** Reads one code cell. A command continued with `\` is reported at the line that starts it. */
function readCell(notebook: Notebook, lines: readonly NotebookLine[]): void {
  const first = lines.find((line) => line.text.trim() !== "")?.text ?? "";
  if (/^\s*%%/.test(first) && !PYTHON_CELL_MAGICS.test(first)) return;
  let quote = "";
  let command: { text: string; source: NotebookLine } | undefined;
  for (const source of lines) {
    if (!command && (quote !== "" || !MAGIC_LINE.test(source.text))) {
      quote = openQuote(quote, source.text);
      notebook.code.push(source);
      continue;
    }
    notebook.code.push({ ...source, text: `${/^\s*/.exec(source.text)?.[0] ?? ""}pass` });
    const text = `${command?.text ?? ""}${source.text}`;
    const start = command?.source ?? source;
    const continued = /\\\s*$/.test(text);
    command = continued ? { text: text.replace(/\\\s*$/, " "), source: start } : undefined;
    if (!continued) readCommand(notebook, text, start);
  }
}

/** `source` is one string or a list of line strings; each line keeps the file line of the string that holds it. */
function cellLines(source: Node, cell: number, lineAt: (offset: number) => number): NotebookLine[] {
  const list = source.type === "array";
  const lines: NotebookLine[] = [];
  let open = false;
  for (const [index, node] of (list ? (source.children ?? []) : [source]).entries()) {
    if (typeof node.value !== "string") continue;
    const jsonPointer = `/cells/${cell - 1}/source${list ? `/${index}` : ""}`;
    const parts = node.value.split(/\r?\n/);
    // The newline that ends a string does not start another line.
    if (parts.length > 1 && parts.at(-1) === "") parts.pop();
    for (const [part, text] of parts.entries()) {
      // A list element without a trailing newline continues in the next element.
      const previous = lines.at(-1);
      if (part === 0 && open && previous) {
        previous.text += text;
        continue;
      }
      lines.push({
        text,
        line: lineAt(node.offset),
        notebook: { jsonPointer, cell, cellLine: lines.length + 1 },
      });
    }
    open = !node.value.endsWith("\n");
  }
  return lines;
}

function lineFinder(contents: string): (offset: number) => number {
  const starts = [0];
  for (let at = contents.indexOf("\n"); at >= 0; at = contents.indexOf("\n", at + 1)) starts.push(at + 1);
  return (offset) => {
    let low = 0;
    let high = starts.length;
    while (high - low > 1) {
      const middle = (low + high) >> 1;
      if ((starts[middle] ?? 0) <= offset) low = middle;
      else high = middle;
    }
    return low + 1;
  };
}

/** The interpreter that last ran the notebook, from `metadata.language_info`. Colab often records none. */
function kernelVersion(root: Node, lineAt: (offset: number) => number): Notebook["kernel"] {
  const info = findNodeAtLocation(root, ["metadata", "language_info"]);
  if (!info || findNodeAtLocation(info, ["name"])?.value !== "python") return undefined;
  const node = findNodeAtLocation(info, ["version"]);
  if (typeof node?.value !== "string" || !/^\d+\.\d+(?:\.\d+)?$/.test(node.value)) return undefined;
  return { version: node.value, line: lineAt(node.offset), jsonPointer: "/metadata/language_info/version" };
}

/** Undefined when the text is not an nbformat 4 notebook. */
export function parseNotebook(contents: string): Notebook | undefined {
  const errors: ParseError[] = [];
  let root: Node | undefined;
  try {
    root = parseTree(contents, errors, { disallowComments: true });
  } catch {
    // Nesting deep enough to exhaust the stack is not a notebook.
    return undefined;
  }
  const cells = root && findNodeAtLocation(root, ["cells"]);
  if (errors.length > 0 || !root || cells?.type !== "array") return undefined;
  const lineAt = lineFinder(contents);
  const kernel = kernelVersion(root, lineAt);
  const notebook: Notebook = { code: [], packages: [], condaPython: [], ...(kernel ? { kernel } : {}) };
  for (const [index, cell] of (cells.children ?? []).entries()) {
    const source = findNodeAtLocation(cell, ["source"]);
    if (source && findNodeAtLocation(cell, ["cell_type"])?.value === "code")
      readCell(notebook, cellLines(source, index + 1, lineAt));
  }
  return notebook;
}
