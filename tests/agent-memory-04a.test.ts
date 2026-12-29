import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import { Ajv2020 } from "ajv/dist/2020.js";

import { isAgentEvent } from "../src/agent-memory/events.js";

const spec = "docs/spec/agent-memory";
const read = (file: string): unknown => JSON.parse(readFileSync(file, "utf8"));
const schema = new Ajv2020({ strict: false }).compile(read("schemas/agent-event.v1.schema.json") as object);

test("the schema and the runtime check agree on every sample", () => {
  for (const kind of ["valid", "invalid"] as const) {
    for (const name of readdirSync(join(spec, "v1/examples", kind))) {
      const event = read(join(spec, "v1/examples", kind, name));
      assert.equal(schema(event), kind === "valid", `schema: ${kind}/${name}`);
      assert.equal(isAgentEvent(event), kind === "valid", `runtime: ${kind}/${name}`);
    }
  }
});

test("the external validator passes the samples without Offing imports", () => {
  const script = join(spec, "conformance/check.mjs");
  execFileSync(process.execPath, [script]);
  assert.doesNotMatch(readFileSync(script, "utf8"), /from "\.|dist\//);
});
