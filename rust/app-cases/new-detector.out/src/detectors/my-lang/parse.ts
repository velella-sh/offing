/**
 * Parser for my-lang declarations.
 *
 * File contents are untrusted input, so this parser:
 *   - is pure: contents in, declarations out, with no file, network, clock, or process access;
 *   - never evaluates what it reads and never executes tools;
 *   - is bounded: input above `MAXIMUM_INPUT_BYTES` or a line above `MAXIMUM_LINE_LENGTH` yields nothing;
 *   - returns nothing, not an error, for forms it does not support (dynamic values, unknown syntax). List each
 *     such form here so the limits are documented where they are enforced:
 *
 *       - (none documented yet)
 */

export const MAXIMUM_INPUT_BYTES = 1024 * 1024;
export const MAXIMUM_LINE_LENGTH = 4096;

export interface MyLangDeclaration {
  /** The declared value, exactly as written. */
  value: string;
  /** The 1-based line of the declaration, so findings point at the exact place. */
  line: number;
}

export function parseMyLang(contents: string): MyLangDeclaration[] {
  if (Buffer.byteLength(contents, "utf8") > MAXIMUM_INPUT_BYTES) return [];

  const declarations: MyLangDeclaration[] = [];
  for (const [index, line] of contents.split(/\r?\n/).entries()) {
    if (line.length > MAXIMUM_LINE_LENGTH) continue;
    // Recognize one declaration per line here and push { value, line: index + 1 }.
    void index;
  }
  return declarations;
}
