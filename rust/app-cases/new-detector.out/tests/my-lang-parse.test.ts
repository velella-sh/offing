import assert from "node:assert/strict";
import { test } from "node:test";

import { MAXIMUM_INPUT_BYTES, MAXIMUM_LINE_LENGTH, parseMyLang } from "../src/detectors/my-lang/parse.js";

test("empty input has no declarations", () => {
  assert.deepEqual(parseMyLang(""), []);
});

test("input that is too large, or lines that are too long, give nothing instead of an error", () => {
  assert.deepEqual(parseMyLang("x".repeat(MAXIMUM_INPUT_BYTES + 1)), []);
  assert.doesNotThrow(() => parseMyLang(`${"x".repeat(MAXIMUM_LINE_LENGTH + 1)}\n`));
});

test("junk never throws", () => {
  for (const junk of ["\u0000\u0001\u0002", "\uFEFF", "}}}{{{", "\r\n\r\n", "a\nb\n".repeat(1000)]) {
    assert.doesNotThrow(() => parseMyLang(junk), JSON.stringify(junk.slice(0, 12)));
  }
});

test("the same input always gives the same declarations, with 1-based lines", () => {
  const input = "first\nsecond\r\nthird\n";
  const result = parseMyLang(input);
  assert.deepEqual(parseMyLang(input), result);
  for (const declaration of result) assert.ok(Number.isInteger(declaration.line) && declaration.line >= 1);
});

// Add one test per declaration form the parser reads, using the fixtures in tests/fixtures/my-lang/, and one
// per lookalike it must ignore.
