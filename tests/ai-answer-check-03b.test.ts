import assert from "node:assert/strict";
import { test } from "node:test";

import { extractAnswer } from "../src/answer-check/extract.js";
import { validVirtualPath } from "../src/answer-check/virtual-path.js";
import { classifyInstruction } from "../src/instruction-audit/classify.js";

test("the source map preserves ordered fences, virtual filenames and CRLF offsets", () => {
  const lf = [
    "# Setup",
    "~~~dockerfile file=containers/Dockerfile",
    "FROM node:16",
    "~~~",
    "````bash",
    "# shell",
    "$ npm install request@2.88.2",
    "````",
    "```json file=../escape.json",
    "{}",
    "```",
    "```haskell",
    "main = pure ()",
    "```",
    "```yaml",
    "kind: Deployment",
    "apiVersion: apps/v1",
    "```",
    "```bash",
    "git status",
  ].join("\n");
  const parsed = extractAnswer(lf);
  assert.deepEqual(extractAnswer(lf.replaceAll("\n", "\r\n")), parsed);
  assert.deepEqual(
    parsed.blocks.map(({ number, line, contentLine, kind }) => [number, line, contentLine, kind]),
    [
      [1, 2, 3, "typed"],
      [2, 5, 6, "shell"],
      [3, 9, 10, "unavailable"],
      [4, 12, 13, "unavailable"],
      [5, 15, 16, "typed"],
      [6, 19, 20, "unavailable"],
    ],
  );
  assert.equal(parsed.blocks[0]?.virtualPath, "containers/Dockerfile");
  assert.equal(parsed.blocks[2]?.reason, "invalid-virtual-path");
  assert.equal(parsed.blocks[3]?.reason, "unsupported-language");
  assert.equal(parsed.blocks[4]?.virtualPath, "deployment.yaml");
  assert.equal(parsed.blocks[5]?.reason, "unclosed-fence");
  assert.equal(parsed.blocks.flatMap(classifyInstruction).find(({ kind }) => kind === "package")?.line, 7);
});

test("dotted or platform-reserved paths and unbounded extractions are refused", () => {
  for (const candidate of [
    "../test.js",
    "/absolute.js",
    "C:\\file.js",
    "C:drive.js",
    ".git/config",
    "nul",
    "x//file",
    ".",
  ]) {
    assert.equal(validVirtualPath(candidate), false, candidate);
  }
  assert.equal(validVirtualPath(".github/workflows/test.yml"), true);
  assert.equal(extractAnswer("x".repeat(1_000_001)).truncated, "byte-limit");
  const capped = extractAnswer("~~~sh\nnpm install request\n~~~\n".repeat(101));
  assert.equal(capped.truncated, "block-limit");
  assert.equal(capped.blocks.length, 100);
});
