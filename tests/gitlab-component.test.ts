import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { test } from "node:test";

import { parse, parseAllDocuments } from "yaml";

interface Input {
  default?: unknown;
  options?: unknown[];
}

async function load() {
  const [spec, body] = parseAllDocuments(await readFile(resolve("templates/offing.yml"), "utf8"));
  const action = parse(await readFile(resolve("action.yml"), "utf8")) as { inputs: Record<string, Input> };
  const pkg = JSON.parse(await readFile(resolve("package.json"), "utf8")) as { version: string };
  return {
    inputs: (spec!.toJS() as { spec: { inputs: Record<string, Input> } }).spec.inputs,
    body: body!.toJS() as Record<
      string,
      { script: string[]; artifacts: { when: string; paths: string[]; reports: { codequality: string } } }
    >,
    action,
    pkg,
  };
}

// Settings of .offing.json rather than Action inputs.
const SETTING_DEFAULTS: Record<string, string> = {
  "baseline-warn-days": "14",
  "on-expired": "resurface",
  "min-support-days": "",
  "fail-within": "",
};

test("the GitLab component mirrors the baseline inputs and explicitly gates at high", async () => {
  const { inputs, action } = await load();
  for (const name of [
    "path",
    "baseline",
    "baseline-warn-days",
    "on-expired",
    "min-support-days",
    "fail-on-severity",
    "fail-on-eol",
    "fail-within",
  ]) {
    assert.equal(
      String(inputs[name.replaceAll("-", "_")]?.default),
      name === "fail-on-severity" ? "high" : String(action.inputs[name]?.default ?? SETTING_DEFAULTS[name]),
      `unexpected default for "${name}"`,
    );
  }
  assert.equal(inputs.scan_image?.default, "");
});

test("the GitLab component pins the package version it is released with", async () => {
  const { inputs, pkg } = await load();
  assert.equal(inputs.version?.default, pkg.version);
});

test("the GitLab component uses only declared inputs and keeps the report when the gate fails", async () => {
  const { inputs, body } = await load();
  const text = await readFile(resolve("templates/offing.yml"), "utf8");
  for (const [, name] of text.matchAll(/\$\[\[\s*inputs\.(\w+)\s*\]\]/g))
    assert.ok(name! in inputs, `input "${name}" is used but not declared`);
  assert.equal(body.offing!.artifacts.when, "always");
  assert.ok(body.offing!.artifacts.reports.codequality);
  assert.ok(body.offing!.artifacts.paths.includes("$[[ inputs.image_report_name ]]"));
});

test("the GitLab component passes lifecycle gate flags and scans an optional container image", async () => {
  const { inputs, body } = await load();
  assert.ok(inputs.fail_on_eol);
  assert.ok(inputs.fail_within);
  assert.ok(inputs.scan_image);
  assert.ok(inputs.image_report_name);
  const script = body.offing!.script.join("\n");
  assert.ok(script.includes("--fail-on-eol"));
  assert.ok(script.includes("--fail-within"));
  assert.ok(script.includes("--image"));
  assert.ok(script.includes('image="$OFFING_PATH/$image"'));
  assert.ok(script.includes('offing scan "$@" --json > "$OFFING_REPORT"'));
});
