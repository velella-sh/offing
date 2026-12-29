import assert from "node:assert/strict";
import { test } from "node:test";

import { parseBrowserExtensions } from "../src/detectors/browser-extensions/parse.js";

test("only a WebExtension manifest is read", () => {
  for (const contents of [
    "",
    "}}}{{{",
    '{ "name": "Web app", "display": "standalone" }',
    '{ "manifest_version": "2" }',
    '{ "manifest_version": 4 }',
    "[2]",
    "x".repeat(2 * 1024 * 1024),
  ]) {
    assert.equal(parseBrowserExtensions(contents), undefined, contents.slice(0, 40));
  }
});

test("the version, keys and Gecko settings are read with 1-based lines", () => {
  const manifest = '{\n"manifest_version": 2,\n"applications": { "gecko": {} },\n"page_action": {}\n}';
  assert.deepEqual(parseBrowserExtensions(manifest), {
    version: "2",
    line: 2,
    keys: [{ key: "page_action", line: 4 }],
    gecko: true,
  });
});
