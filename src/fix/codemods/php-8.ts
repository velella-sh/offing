import { defineCodemod } from "../kit/define.js";
import { sourceFiles } from "../../source-files.js";
import { checkoutSourceIgnored } from "../../usage/checkout.js";
import { maskCodeLine, type MaskState } from "../../usage/masking.js";
import type { FilePatch, Refuse } from "../types.js";
import { type Edit, patchFor } from "./shared/edits.js";
import { readRepositoryFile } from "./shared/source.js";
import { refusalAt } from "./shared/targets.js";

const RULE = {
  id: "php.language.php8-removal",
  title: "PHP 8 removed this syntax or function",
  severity: "high",
} as const;

const RENAMES: Readonly<Record<string, string>> = {
  is_real: "is_float",
  read_exif_data: "exif_read_data",
  imap_header: "imap_headerinfo",
  mbereg: "mb_ereg",
  mberegi: "mb_eregi",
  mbereg_replace: "mb_ereg_replace",
  mberegi_replace: "mb_eregi_replace",
  mbereg_match: "mb_ereg_match",
  mbereg_search: "mb_ereg_search",
  mbsplit: "mb_split",
  mbregex_encoding: "mb_regex_encoding",
};

const MANUAL: Readonly<Record<string, string>> = {
  create_function: "rewrite it as a closure; the code is a string",
  each: "the loop that replaces it depends on how the array pointer is used",
  money_format: "NumberFormatter needs a locale and a currency",
  convert_cyr_string: "name the source and target encodings for mb_convert_encoding",
  ezmlm_hash: "it has no replacement",
  fgetss: "strip_tags on a line does not keep state across lines",
  gzgetss: "strip_tags on a line does not keep state across lines",
  image2wbmp: "imagewbmp takes different arguments",
  jpeg2wbmp: "it has no replacement",
  png2wbmp: "it has no replacement",
  ldap_sort: "sort the entries after ldap_get_entries",
  hebrevc: "it combined hebrev and nl2br; check where the result is printed",
  __autoload: "register the loader with spl_autoload_register",
};

const CALL = String.raw`(?<![\w$>:])(?<!\w\\)(?<!\bfunction\s+&?)(?<!\bnew\s+\\?)`;

const callPattern = (names: readonly string[]): RegExp => new RegExp(`${CALL}\\b(${names.join("|")})(?=\\s*\\()`, "gi");

interface Region {
  start: number;
  code: string;
}

function phpRegions(text: string): Region[] {
  const regions: Region[] = [];
  const opener = /<\?(?:php\b|=)/g;
  // Line by line, so a `?>` written in a comment or a string does not close the block.
  for (let match = opener.exec(text); match; match = opener.exec(text)) {
    const state: MaskState = { blockComment: false };
    let code = "";
    for (let at = match.index; at < text.length; ) {
      const newline = text.indexOf("\n", at);
      const end = newline === -1 ? text.length : newline;
      const masked = maskCodeLine(text.slice(at, end), "php", state);
      const close = masked.indexOf("?>");
      if (close !== -1) {
        code += masked.slice(0, close + 2);
        break;
      }
      code += newline === -1 ? masked : `${masked}\n`;
      at = end + 1;
    }
    regions.push({ start: match.index, code });
    opener.lastIndex = match.index + code.length;
  }
  return regions;
}

interface Source {
  path: string;
  text: string;
  regions: Region[];
}

interface Note {
  offset: number;
  reason: string;
}

interface Rewrite {
  edits: Edit[];
  notes: Note[];
}

function renameCalls(region: Region, declared: ReadonlySet<string>, out: Rewrite): void {
  for (const match of region.code.matchAll(callPattern(Object.keys(RENAMES)))) {
    const name = match[0].toLowerCase();
    const replacement = RENAMES[name];
    if (replacement === undefined || declared.has(name)) continue;
    const start = region.start + match.index;
    out.edits.push({ start, end: start + name.length, replacement });
  }
}

function constantCalls(region: Region, declared: ReadonlySet<string>, out: Rewrite): void {
  const pattern = new RegExp(
    String.raw`${CALL}(?:\\)?\b(get_magic_quotes_gpc|get_magic_quotes_runtime|restore_include_path)\s*\(\s*\)`,
    "gi",
  );
  for (const match of region.code.matchAll(pattern)) {
    const name = match[1]?.toLowerCase() ?? "";
    if (declared.has(name)) continue;
    const start = region.start + match.index;
    const replacement = name === "restore_include_path" ? "ini_restore('include_path')" : "false";
    out.edits.push({ start, end: start + match[0].length, replacement });
  }
}

function castsAndConstants(region: Region, out: Rewrite): void {
  const patterns: [RegExp, string][] = [
    [/(?<![\w$\])])\(\s*real\s*\)/gi, "(float)"],
    [/(?<![\w$>:])FILTER_SANITIZE_MAGIC_QUOTES\b/g, "FILTER_SANITIZE_ADD_SLASHES"],
  ];
  for (const [pattern, replacement] of patterns) {
    for (const match of region.code.matchAll(pattern)) {
      const start = region.start + match.index;
      out.edits.push({ start, end: start + match[0].length, replacement });
    }
  }
  for (const match of region.code.matchAll(/(?<![\w$\])])\(\s*unset\s*\)(?=\s*\$)/gi)) {
    out.notes.push({ offset: region.start + match.index, reason: "The `(unset)` cast was removed; use `null`." });
  }
}

function closing(code: string, open: number): number {
  let depth = 0;
  for (let index = open; index < code.length; index += 1) {
    const character = code.charAt(index);
    if ("([{".includes(character)) depth += 1;
    else if (")]}".includes(character)) {
      depth -= 1;
      if (depth === 0) return index;
    } else if (character === ";") return -1;
  }
  return -1;
}

function curlyOffsets(region: Region, text: string, out: Rewrite): void {
  const pattern = /\$[A-Za-z_\u0080-\uffff][\w\u0080-\uffff]*(?:(?:->|::\$)\w+|\[[^[\]\n]*\])*\{/g;
  const visit = (open: number): void => {
    const close = closing(region.code, open);
    const inner = close === -1 ? "" : text.slice(region.start + open + 1, region.start + close);
    if (inner.trim() === "" || inner.includes("\n")) return;
    out.edits.push({ start: region.start + open, end: region.start + open + 1, replacement: "[" });
    out.edits.push({ start: region.start + close, end: region.start + close + 1, replacement: "]" });
    if (region.code.charAt(close + 1) === "{") visit(close + 1);
  };
  for (const match of region.code.matchAll(pattern)) visit(match.index + match[0].length - 1);
}

function curlyInStrings(region: Region, text: string, out: Rewrite): void {
  const original = text.slice(region.start, region.start + region.code.length);
  for (const match of original.matchAll(/\{\$\w+(?:->\w+|\[[^\]\n]*\])*\{[^{}\n]*\}\}/g)) {
    if (region.code.charAt(match.index) !== " ") continue;
    out.notes.push({ offset: region.start + match.index, reason: "A curly brace offset inside a string." });
  }
}

function callArguments(region: Region, open: number): [number, number][] {
  const close = closing(region.code, open);
  if (close === -1) return [];
  const spans: [number, number][] = [];
  let start = open + 1;
  let depth = 0;
  for (let index = start; index <= close; index += 1) {
    const character = region.code.charAt(index);
    if (index === close || (depth === 0 && character === ",")) {
      spans.push([region.start + start, region.start + index]);
      start = index + 1;
    } else if ("([{".includes(character)) depth += 1;
    else if (")]}".includes(character)) depth -= 1;
  }
  return spans;
}

const PLAIN_STRING = /^(?:'(?:[^'\\]|\\.)*'|"(?:[^"\\$]|\\.)*")$/;

function reversedImplode(region: Region, text: string, declared: ReadonlySet<string>, out: Rewrite): void {
  for (const match of region.code.matchAll(callPattern(["implode", "join"]))) {
    if (declared.has(match[0].toLowerCase())) continue;
    const spans = callArguments(region, region.code.indexOf("(", match.index));
    if (spans.length !== 2) continue;
    const [first, second] = spans.map(([start, end]) => {
      const raw = text.slice(start, end);
      const value = raw.trim();
      const from = start + raw.indexOf(value);
      return { start: from, end: from + value.length, value };
    });
    if (!first || !second || /^['"]/.test(first.value) || !PLAIN_STRING.test(second.value)) continue;
    out.edits.push({ start: first.start, end: first.end, replacement: second.value });
    out.edits.push({ start: second.start, end: second.end, replacement: first.value });
  }
}

function manualCalls(region: Region, declared: ReadonlySet<string>, out: Rewrite): void {
  const declaration = /\bfunction\s+&?(__autoload)\s*\(/gi;
  const calls = callPattern(Object.keys(MANUAL).filter((name) => name !== "__autoload"));
  for (const match of [...region.code.matchAll(calls), ...region.code.matchAll(declaration)]) {
    const name = (match[1] ?? match[0]).toLowerCase();
    if (declared.has(name) && name !== "__autoload") continue;
    out.notes.push({
      offset: region.start + match.index,
      reason: `\`${name}\` was removed: ${MANUAL[name] ?? "it needs a manual change"}.`,
    });
  }
}

function rewrite(source: Source, declared: ReadonlySet<string>): Rewrite {
  const out: Rewrite = { edits: [], notes: [] };
  for (const region of source.regions) {
    renameCalls(region, declared, out);
    constantCalls(region, declared, out);
    castsAndConstants(region, out);
    curlyOffsets(region, source.text, out);
    curlyInStrings(region, source.text, out);
    reversedImplode(region, source.text, declared, out);
    manualCalls(region, declared, out);
  }
  return out;
}

async function phpSources(root: string, refuse: Refuse | undefined): Promise<Source[]> {
  const files = (await sourceFiles(root, { include: (language) => language === "php" }))
    .filter(({ path }) => !checkoutSourceIgnored(path))
    .sort((left, right) => left.path.localeCompare(right.path));
  const sources: Source[] = [];
  for (const { path } of files) {
    const file = await readRepositoryFile(root, path);
    if (!("reason" in file)) sources.push({ path, text: file.text, regions: phpRegions(file.text) });
    else refusalAt(refuse, RULE, "php", { path }, file.reason);
  }
  return sources;
}

function declaredFunctions(sources: readonly Source[]): Set<string> {
  const names = sources.flatMap(({ regions }) =>
    regions.flatMap(({ code }) => [...code.matchAll(/\bfunction\s+&?(\w+)\s*\(/g)].map((match) => match[1] ?? "")),
  );
  return new Set(names.map((name) => name.toLowerCase()).filter((name) => name !== "__autoload"));
}

/** Rewrites what PHP 8 removed with one spelling; lists the rest. */
export const php8Fixer = defineCodemod({
  id: "php-8",
  rules: [RULE.id],
  async plan(result, refuse) {
    const sources = await phpSources(result.root, refuse);
    const declared = declaredFunctions(sources);
    const patches: FilePatch[] = [];
    for (const source of sources) {
      const { edits, notes } = rewrite(source, declared);
      for (const { offset, reason } of notes) {
        const before = source.text.slice(0, offset).split("\n");
        const location = { path: source.path, line: before.length, column: (before.at(-1)?.length ?? 0) + 1 };
        refusalAt(refuse, RULE, "php", location, reason);
      }
      const patch = patchFor(source.path, source.text, edits);
      if (patch) patches.push(patch);
    }
    return patches;
  },
});
