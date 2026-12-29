import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";

import { answerSourceLine } from "../src/answer-check/contracts.js";
import { extractAnswer } from "../src/answer-check/extract.js";

test("the extraction contract maps local lines and carries section and virtual file metadata", async () => {
  const content = await readFile("tests/fixtures/ai-answer-check-03d/mixed.md", "utf8");
  const document = extractAnswer(content);
  assert.deepEqual(extractAnswer(content.replaceAll("\n", "\r\n")), document);
  const [docker, workflow] = document.blocks;
  assert.ok(docker);
  assert.ok(workflow);
  assert.deepEqual(docker.sections, ["Private acceptance fixture"]);
  assert.equal(docker.virtualPath, "containers/Dockerfile");
  assert.equal(answerSourceLine(docker, 1), 4);
  assert.equal(answerSourceLine(workflow, 4), 11);
  const [incomplete] = extractAnswer("~~~sh\r\nnpm install request").blocks;
  assert.equal(incomplete?.reason, "unclosed-fence");
  assert.equal(incomplete?.contentLine, 2);
});
