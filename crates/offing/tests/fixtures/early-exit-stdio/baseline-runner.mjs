import { performance } from "node:perf_hooks";
import path from "node:path";

import { runProcess } from "../../../../../src/agent-drivers/process.ts";

const fixtureDir = process.env.FIXTURE_DIR;
const stateDir = process.env.STATE_DIR;
const started = performance.now();
const output = await runProcess(
  process.execPath,
  [path.join(fixtureDir, "parent.cjs")],
  {
    cwd: stateDir,
    timeoutMs: Number(process.env.TIMEOUT_MS),
    env: {
      ...process.env,
      FIXTURE_DIR: fixtureDir,
      STATE_DIR: stateDir,
      STDIO_MODE: process.env.STDIO_MODE,
    },
  },
);
console.log(JSON.stringify({ elapsedMs: Math.round(performance.now() - started), output }));
