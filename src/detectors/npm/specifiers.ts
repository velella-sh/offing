import type { SourceLanguage } from "../../domain.js";
import { maskCodeLine, type MaskState } from "../../usage/masking.js";

/** A literal `npm:` or `jsr:` import specifier, as Deno and Bun scripts write a dependency. */
export interface ImportSpecifier {
  registry: "npm" | "jsr";
  name: string;
  /** The version or range after `@`; empty when the specifier names none. */
  range: string;
  subpath: string;
  /** The whole specifier, without quotes. */
  text: string;
  line: number;
  /** 1-based column of the specifier's first character. */
  column: number;
  /** Character offset of the specifier in the file. */
  start: number;
}

const IMPORT = /(\b(?:from|import|require)\b\s*\(?\s*)(["'`])((?:npm|jsr):[^"'`]*)\2(\s*\+)?/g;
const SPECIFIER = /^(npm|jsr):\/?((?:@[^/@\s]+\/)?[^/@\s]+)(?:@([^/]+))?(\/.*)?$/;

export interface ImportSpecifiers {
  literal: ImportSpecifier[];
  /** Specifiers built at run time, which have no one value to judge. */
  computed: { text: string; line: number }[];
}

/** Reads the specifiers of `import`, `export from`, `import()` and `require()`, skipping comments and strings. */
export function importSpecifiers(source: string, language: SourceLanguage): ImportSpecifiers {
  const found: ImportSpecifiers = { literal: [], computed: [] };
  const state: MaskState = { blockComment: false };
  let offset = 0;
  for (const [index, raw] of source.split("\n").entries()) {
    const masked = maskCodeLine(raw, language, state);
    for (const match of raw.matchAll(IMPORT)) {
      const [, lead = "", quote = "", text = "", concatenated] = match;
      // A keyword the mask blanked sits inside a comment or a string.
      if (masked[match.index] !== raw[match.index]) continue;
      const line = index + 1;
      if (concatenated || (quote === "`" && text.includes("${"))) {
        found.computed.push({ text, line });
        continue;
      }
      const [, registry, name, range = "", subpath = ""] = SPECIFIER.exec(text) ?? [];
      if ((registry !== "npm" && registry !== "jsr") || !name) continue;
      const column = match.index + lead.length + quote.length + 1;
      found.literal.push({ registry, name, range, subpath, text, line, column, start: offset + column - 1 });
    }
    offset += raw.length + 1;
  }
  return found;
}
