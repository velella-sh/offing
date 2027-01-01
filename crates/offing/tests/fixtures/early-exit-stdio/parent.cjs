const { spawn } = require("node:child_process");
const fs = require("node:fs");
const path = require("node:path");

const fixtureDir = process.env.FIXTURE_DIR;
const stateDir = process.env.STATE_DIR;
const ready = path.join(stateDir, "child-ready.txt");
const exited = path.join(stateDir, "parent-exit.txt");
const mode = process.env.STDIO_MODE || "inherit";
const stdio =
  mode === "fds"
    ? ["ignore", 1, 2]
    : mode === "streams"
      ? ["ignore", process.stdout, process.stderr]
      : ["ignore", "inherit", "inherit"];
const child = spawn(process.execPath, [path.join(fixtureDir, "child.cjs")], { stdio });
child.unref();

function waitForChild() {
  if (fs.existsSync(ready)) {
    fs.writeFileSync(exited, "0");
    process.exit(0);
  }
  setTimeout(waitForChild, 10);
}

waitForChild();
