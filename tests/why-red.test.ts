import assert from "node:assert/strict";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";

import type { Finding } from "../src/domain.js";
import { readRunEvidence, redCauses, whyRedText } from "../src/why-red.js";

const finding = (ruleId: string, line: number) =>
  ({ ruleId, location: { path: ".github/workflows/ci.yml", line } }) as Finding;
const causes = (contents: string, findings: Finding[] = []) => redCauses([{ file: "failed.log", contents }], findings);
const artifact =
  "2026-12-28T00:00:00Z ##[error]This request has been automatically failed because it uses a deprecated version of `actions/upload-artifact: v3`.";

test("a removal message on an error line is the cause, linked to its declaration", () => {
  const [cause, ...rest] = causes(`build\n${artifact}\n${artifact}`, [
    finding("github-actions.upload-artifact.retired", 14),
    finding("github-actions.upload-artifact.node20", 20),
  ]);
  assert.equal(rest.length, 0);
  assert.equal(cause?.subject, "actions/upload-artifact v3");
  assert.equal(cause?.evidence.position, "line 2");
  assert.deepEqual(cause?.declaredAt, [".github/workflows/ci.yml:14"]);
  assert.doesNotMatch(cause?.evidence.text ?? "", /##\[/);
});

test("each removal message names what is gone", () => {
  const subjects = causes(
    [
      "##[error]The `set-env` command is disabled. Please upgrade to using Environment Files.",
      "##[error]This is a scheduled Ubuntu 20.04 brownout. Ubuntu 20.04 LTS runner will be removed on 2025-04-15.",
      "##[error]The configuration 'macos-12-us-default' is not supported",
    ].join("\n"),
    [finding("github-actions.runner.ubuntu-20-04", 3)],
  );
  assert.deepEqual(
    subjects.map(({ subject }) => subject),
    ["the set-env workflow command", "the Ubuntu 20.04 runner", "the macos-12 runner"],
  );
  assert.deepEqual(subjects[1]?.declaredAt, [".github/workflows/ci.yml:3"]);
});

test("warnings, echoed scripts and other errors stay unknown", () => {
  const log = [
    "##[warning]The `set-env` command is disabled",
    '\u001b[36;1mecho "##[error]The `set-env` command is disabled"\u001b[0m',
    "The `set-env` command is disabled",
    "##[error]Process completed with exit code 1.",
  ].join("\n");
  assert.deepEqual(causes(log), []);
  assert.match(whyRedText([]), /unknown/);
});

test("only failure annotations are evidence", () => {
  const message = "This is a scheduled Windows Server 2019 brownout.";
  assert.deepEqual(causes(JSON.stringify([{ annotation_level: "warning", message }])), []);
  const [cause] = causes(JSON.stringify([{ annotation_level: "failure", message }]));
  assert.equal(cause?.subject, "the Windows Server 2019 runner");
  assert.equal(cause?.evidence.position, "annotation 1");
});

test("a missing run log is a usage error", async () => {
  const directory = await mkdtemp(join(tmpdir(), "offing-why-red-"));
  try {
    await writeFile(join(directory, "run.log"), artifact);
    assert.equal((await readRunEvidence([join(directory, "run.log")]))[0]?.contents, artifact);
    await assert.rejects(readRunEvidence([join(directory, "absent.log")]), /run log/);
  } finally {
    await rm(directory, { recursive: true, force: true });
  }
});
