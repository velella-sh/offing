// Validates Offing agent events (offing.agent-event.v1) with Node built-ins only.
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import process from "node:process";
import { fileURLToPath } from "node:url";

const id = /^[A-Za-z0-9_.:@/-]{1,200}$/;
const sha256 = /^[0-9a-f]{64}$/;
const time = /^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(\.\d+)?Z$/;
const fields = "schemaVersion eventId projectId sessionId changeId action dependency at outcome dataVersion".split(" ");
const outcomes = ["rejected", "passed", "no-data", "unsupported", "error"];

const is = (value, pattern) => typeof value === "string" && pattern.test(value);

export function problems(event) {
  if (typeof event !== "object" || event === null || Array.isArray(event)) return ["not an object"];
  const found = Object.keys(event).filter((key) => !fields.includes(key)).map((key) => `unknown field ${key}`);
  if (event.schemaVersion !== "offing.agent-event.v1") found.push("schemaVersion");
  for (const key of ["eventId", "sessionId", "dataVersion"]) if (!is(event[key], id)) found.push(key);
  if (!is(event.projectId, sha256)) found.push("projectId");
  if (event.changeId !== undefined && !is(event.changeId, id)) found.push("changeId");
  if (!is(event.at, time)) found.push("at");
  const rule = event.dependency;
  if (
    rule !== undefined &&
    (!is(rule?.ruleId, id) ||
      (rule.verdict !== undefined && !is(rule.verdict, sha256)) ||
      Object.keys(rule).some((key) => key !== "ruleId" && key !== "verdict"))
  )
    found.push("dependency");
  if (event.action === "session-end") {
    if (event.outcome !== undefined || rule !== undefined) found.push("session-end carries an outcome");
  } else if (event.action !== "edit" || !outcomes.includes(event.outcome)) found.push("action or outcome");
  else if (event.outcome === "rejected" && rule === undefined) found.push("rejected without a rule");
  return found;
}

const read = (file) => JSON.parse(readFileSync(file, "utf8"));

function main(files) {
  let failed = 0;
  const report = (file, expected) => {
    const found = problems(read(file));
    const ok = (found.length === 0) === expected;
    if (!ok) failed += 1;
    process.stdout.write(`${ok ? "ok" : "FAIL"} ${file}${found.length ? `: ${found.join(", ")}` : ""}\n`);
  };
  if (files.length) for (const file of files) report(file, true);
  else {
    const examples = fileURLToPath(new URL("../v1/examples/", import.meta.url));
    for (const kind of ["valid", "invalid"])
      for (const name of readdirSync(join(examples, kind)).sort()) report(join(examples, kind, name), kind === "valid");
  }
  return failed ? 1 : 0;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) process.exitCode = main(process.argv.slice(2));
